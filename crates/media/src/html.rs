//! Saved web pages (`.html`, `.htm`) and EPUB XHTML chapters read in memory (#590).
//!
//! For a saved web page, navigation bars, menus, sidebars, footers, scripts and forms are left
//! out so the model receives the article's own words and tables, while images inside the article
//! are counted and reported beside the file. For an EPUB chapter, the whole chapter body is read
//! with its tables, headings and footnotes.

mod article;
mod entities;
mod parse;

use std::collections::{HashMap, HashSet};

use crate::written::{NoteId, ReadParagraph, Story, Tables, Written};
use article::{
    choose_article, collapse_ws, find_element, is_always_skipped, is_web_chrome, plain_text,
};
use parse::{Element, Node};

/// What reading one EPUB chapter gives: its first heading (if any) and its words, notes and
/// unread image count.
pub(crate) struct ChapterRead {
    pub(crate) heading: Option<String>,
    pub(crate) written: Written,
}

/// Reads a saved web page (`.html`, `.htm`), extracting the article's text without site chrome.
pub(crate) fn read_web_page(bytes: &[u8]) -> Result<Written, String> {
    if looks_binary(bytes) {
        return Err("it is not an HTML page".to_string());
    }
    let html = parse::decode_bytes(bytes);
    let nodes = parse::parse(&html);
    let doc_title = find_first_text(&nodes, "title").map(|t| clean_page_title(&t));
    let body = find_element(&nodes, "body");
    let root_nodes: &[Node] = body.map_or(&nodes, |b| &b.children);
    let page_h1 = find_first_visible_h1(root_nodes);

    let chosen = choose_article(root_nodes);
    let selected_nodes: &[Node] = chosen.map_or(root_nodes, |el| &el.children);

    let mut walker = Walker::for_web_page();
    if find_first_visible_h1(selected_nodes).is_none()
        && let Some(title) = page_h1
            .as_deref()
            .or(doc_title.as_deref())
            .filter(|t| !t.is_empty())
    {
        walker.push_heading(title);
    }
    walker.walk_nodes(selected_nodes);
    let written = Written::of(walker.finish());
    if written.text().trim().is_empty() {
        return Err("it holds no readable text".to_string());
    }
    Ok(written)
}

/// Reads one XHTML/HTML chapter from an EPUB spine in full, preserving headings, tables and
/// footnotes (`epub:type="footnote"` / `noteref`).
pub(crate) fn read_chapter(bytes: &[u8]) -> Result<ChapterRead, String> {
    let html = parse::decode_bytes(bytes);
    let nodes = parse::parse(&html);
    let body = find_element(&nodes, "body");
    let root_nodes: &[Node] = body.map_or(&nodes, |b| &b.children);
    let heading = find_chapter_heading(root_nodes);

    let mut note_targets: HashSet<String> = HashSet::new();
    collect_noteref_targets(root_nodes, &mut note_targets);
    let mut footnote_ids: HashSet<String> = HashSet::new();
    let mut footnote_bodies: HashMap<String, (bool, Vec<kalamu_core::draft::DraftParagraph>)> =
        HashMap::new();
    collect_footnotes(
        root_nodes,
        &note_targets,
        &mut footnote_ids,
        &mut footnote_bodies,
    );

    let mut walker = Walker::for_chapter(footnote_ids, footnote_bodies);
    walker.walk_nodes(root_nodes);
    let written = Written::of(walker.finish());
    Ok(ChapterRead { heading, written })
}

/// Extracts `(href, title)` entries from an EPUB 3 navigation document (`<nav epub:type="toc">`).
pub(crate) fn read_epub_nav(bytes: &[u8]) -> Vec<(String, String)> {
    let html = parse::decode_bytes(bytes);
    let nodes = parse::parse(&html);
    let mut links = Vec::new();
    if let Some(nav) = find_toc_nav(&nodes).or_else(|| find_element(&nodes, "nav")) {
        collect_links(&nav.children, &mut links);
    }
    links
}

fn find_toc_nav(nodes: &[Node]) -> Option<&Element> {
    for node in nodes {
        if let Node::Element(el) = node {
            if el.tag == "nav"
                && el
                    .attr("type")
                    .is_some_and(|v| v.split_whitespace().any(|t| t.eq_ignore_ascii_case("toc")))
            {
                return Some(el);
            }
            if let Some(found) = find_toc_nav(&el.children) {
                return Some(found);
            }
        }
    }
    None
}

fn collect_links(nodes: &[Node], out: &mut Vec<(String, String)>) {
    for node in nodes {
        if let Node::Element(el) = node {
            if el.tag == "a"
                && let Some(href) = el.attr("href")
            {
                let text = collapse_ws(&plain_text(&el.children));
                if !href.is_empty() && !text.is_empty() {
                    out.push((href.to_string(), text));
                }
            }
            collect_links(&el.children, out);
        }
    }
}

fn looks_binary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return true;
    }
    let prefixes: &[&[u8]] = &[
        b"%PDF-",
        b"PK\x03\x04",
        b"\x89PNG\r\n\x1a\n",
        b"\xFF\xD8\xFF",
        b"GIF87a",
        b"GIF89a",
    ];
    if prefixes.iter().any(|p| bytes.starts_with(p)) {
        return true;
    }
    let utf16 = bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]);
    !utf16 && bytes.iter().take(512).filter(|&&b| b == 0).count() > 8
}

fn find_first_text(nodes: &[Node], tag: &str) -> Option<String> {
    let el = find_element(nodes, tag)?;
    let text = collapse_ws(&plain_text(&el.children));
    (!text.is_empty()).then_some(text)
}

fn find_first_visible_h1(nodes: &[Node]) -> Option<String> {
    for node in nodes {
        if let Node::Element(el) = node {
            if is_always_skipped(el) {
                continue;
            }
            if el.tag == "h1" {
                let text = collapse_ws(&plain_text(&el.children));
                if !text.is_empty() {
                    return Some(text);
                }
            }
            if let Some(found) = find_first_visible_h1(&el.children) {
                return Some(found);
            }
        }
    }
    None
}

fn find_chapter_heading(nodes: &[Node]) -> Option<String> {
    for target in ["h1", "h2", "h3"] {
        if let Some(found) = find_first_heading(nodes, target) {
            return Some(found);
        }
    }
    None
}

fn find_first_heading(nodes: &[Node], tag: &str) -> Option<String> {
    for node in nodes {
        if let Node::Element(el) = node {
            if is_always_skipped(el) || is_epub_toc_nav(el) {
                continue;
            }
            if el.tag == tag {
                let text = collapse_ws(&plain_text(&el.children));
                if !text.is_empty() {
                    return Some(text);
                }
            }
            if let Some(found) = find_first_heading(&el.children, tag) {
                return Some(found);
            }
        }
    }
    None
}

fn clean_page_title(title: &str) -> String {
    for sep in [" | ", " — ", " – ", " :: "] {
        if let Some((head, _)) = title.split_once(sep)
            && head.trim().chars().count() >= 12
        {
            return head.trim().to_string();
        }
    }
    title.trim().to_string()
}

fn is_epub_toc_nav(el: &Element) -> bool {
    el.tag == "nav"
        && el.attr("type").is_some_and(|v| {
            v.split_whitespace().any(|t| {
                t.eq_ignore_ascii_case("toc")
                    || t.eq_ignore_ascii_case("landmarks")
                    || t.eq_ignore_ascii_case("page-list")
            })
        })
}

fn collect_noteref_targets(nodes: &[Node], targets: &mut HashSet<String>) {
    for node in nodes {
        if let Node::Element(el) = node {
            if el.tag == "a"
                && is_noteref(el)
                && let Some(id) = local_fragment(el)
            {
                targets.insert(id.to_string());
            }
            collect_noteref_targets(&el.children, targets);
        }
    }
}

fn is_noteref(el: &Element) -> bool {
    let epub_type = el.attr("type").unwrap_or("");
    let role = el.attr("role").unwrap_or("");
    epub_type
        .split_whitespace()
        .any(|t| t.eq_ignore_ascii_case("noteref"))
        || role.eq_ignore_ascii_case("doc-noteref")
}

fn local_fragment(el: &Element) -> Option<&str> {
    let (_, frag) = el.attr("href")?.trim().split_once('#')?;
    let frag = frag.trim();
    (!frag.is_empty()).then_some(frag)
}

fn footnote_kind(el: &Element, targets: &HashSet<String>) -> Option<(String, bool)> {
    let epub_type = el.attr("type").unwrap_or("");
    let role = el.attr("role").unwrap_or("");
    let id = el.attr("id").map(str::trim).filter(|s| !s.is_empty())?;
    let is_endnote = epub_type
        .split_whitespace()
        .any(|t| t.eq_ignore_ascii_case("endnote") || t.eq_ignore_ascii_case("rearnote"))
        || role.eq_ignore_ascii_case("doc-endnote");
    let is_footnote = epub_type
        .split_whitespace()
        .any(|t| t.eq_ignore_ascii_case("footnote"))
        || role.eq_ignore_ascii_case("doc-footnote");
    if is_footnote
        || is_endnote
        || (targets.contains(id)
            && matches!(el.tag.as_str(), "aside" | "li" | "div" | "p" | "section"))
    {
        return Some((id.to_string(), is_endnote));
    }
    None
}

fn collect_footnotes(
    nodes: &[Node],
    targets: &HashSet<String>,
    ids: &mut HashSet<String>,
    bodies: &mut HashMap<String, (bool, Vec<kalamu_core::draft::DraftParagraph>)>,
) {
    for node in nodes {
        if let Node::Element(el) = node {
            if let Some((id, endnote)) = footnote_kind(el, targets) {
                ids.insert(id.clone());
                let mut w = Walker::for_chapter(HashSet::new(), HashMap::new());
                w.walk_nodes(&el.children);
                let paragraphs = w
                    .finish()
                    .paragraphs
                    .into_iter()
                    .map(|p| p.paragraph)
                    .filter(|p| !p.text.trim().is_empty())
                    .collect();
                bodies.insert(id, (endnote, paragraphs));
                continue;
            }
            collect_footnotes(&el.children, targets, ids, bodies);
        }
    }
}

struct Walker {
    web_page: bool,
    story: Story,
    tables: Tables,
    current: Option<Paragraph>,
    footnote_ids: HashSet<String>,
    footnote_bodies: HashMap<String, (bool, Vec<kalamu_core::draft::DraftParagraph>)>,
    in_blockquote: usize,
    in_list: usize,
    before_cell: usize,
}

impl Walker {
    fn for_web_page() -> Self {
        Self {
            web_page: true,
            story: Story::default(),
            tables: Tables::default(),
            current: None,
            footnote_ids: HashSet::new(),
            footnote_bodies: HashMap::new(),
            in_blockquote: 0,
            in_list: 0,
            before_cell: 0,
        }
    }

    fn for_chapter(
        footnote_ids: HashSet<String>,
        footnote_bodies: HashMap<String, (bool, Vec<kalamu_core::draft::DraftParagraph>)>,
    ) -> Self {
        Self {
            web_page: false,
            story: Story::default(),
            tables: Tables::default(),
            current: None,
            footnote_ids,
            footnote_bodies,
            in_blockquote: 0,
            in_list: 0,
            before_cell: 0,
        }
    }

    fn push_heading(&mut self, text: &str) {
        self.flush();
        let mut p = ReadParagraph::new(self.tables.cell());
        p.paragraph.heading = true;
        p.push(text.trim());
        self.story.paragraphs.push(p.finished());
    }

    fn finish(mut self) -> Story {
        self.flush();
        self.story
    }

    fn flush(&mut self) {
        if let Some(p) = self.current.take()
            && (!p.read.paragraph.text.trim().is_empty() || !p.read.calls.is_empty())
        {
            self.story.paragraphs.push(p.read.finished());
        }
    }

    fn open_paragraph(&mut self, heading: bool) {
        self.flush();
        let mut read = ReadParagraph::new(self.tables.cell());
        read.paragraph.heading = heading;
        read.paragraph.quotation = self.in_blockquote > 0;
        read.paragraph.list = self.in_list > 0;
        self.current = Some(Paragraph::of(read));
    }

    fn ensure_paragraph(&mut self) -> &mut Paragraph {
        let cell = self.tables.cell();
        let quotation = self.in_blockquote > 0;
        let list = self.in_list > 0;
        self.current.get_or_insert_with(|| {
            let mut read = ReadParagraph::new(cell);
            read.paragraph.quotation = quotation;
            read.paragraph.list = list;
            Paragraph::of(read)
        })
    }

    fn walk_nodes(&mut self, nodes: &[Node]) {
        for node in nodes {
            match node {
                Node::Text(t) => {
                    if t.chars().all(char::is_whitespace) {
                        if let Some(p) = self.current.as_mut() {
                            p.words(t);
                        }
                    } else {
                        self.ensure_paragraph().words(t);
                    }
                }
                Node::Element(el) => self.walk_element(el),
            }
        }
    }

    fn walk_element(&mut self, el: &Element) {
        if self.web_page && is_web_chrome(el) {
            return;
        }
        if !self.web_page && (is_always_skipped(el) || is_epub_toc_nav(el)) {
            return;
        }
        if let Some(id) = el.attr("id")
            && self.footnote_ids.contains(id.trim())
        {
            return;
        }
        match el.tag.as_str() {
            "img" => {
                if !is_tracking_pixel(el) {
                    self.story.unread.pictures += 1;
                }
            }
            "svg" => self.story.unread.pictures += 1,
            "br" => {
                if let Some(p) = self.current.as_mut() {
                    p.mark("\n");
                }
            }
            "a" if is_noteref(el) => {
                if let Some(id) = local_fragment(el)
                    && let Some((endnote, paragraphs)) = self.footnote_bodies.get(id).cloned()
                {
                    let note = NoteId {
                        endnote,
                        id: id.to_string(),
                    };
                    self.story.notes.entry(note.clone()).or_insert(paragraphs);
                    self.ensure_paragraph().read.call(note);
                    return;
                }
                self.walk_nodes(&el.children);
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.open_paragraph(true);
                self.walk_nodes(&el.children);
                self.flush();
            }
            "p" | "dt" | "dd" | "figcaption" | "pre" | "li" => {
                self.open_paragraph(false);
                self.walk_nodes(&el.children);
                self.flush();
            }
            "blockquote" => {
                self.flush();
                self.in_blockquote += 1;
                self.walk_nodes(&el.children);
                self.flush();
                self.in_blockquote = self.in_blockquote.saturating_sub(1);
            }
            "ul" | "ol" => {
                self.flush();
                self.in_list += 1;
                self.walk_nodes(&el.children);
                self.flush();
                self.in_list = self.in_list.saturating_sub(1);
            }
            "table" => {
                self.flush();
                self.tables.opened();
                self.walk_nodes(&el.children);
                self.flush();
                self.tables.closed();
            }
            "tr" => {
                self.flush();
                self.tables.next_row();
                self.walk_nodes(&el.children);
                self.flush();
            }
            "td" | "th" => {
                self.flush();
                self.tables.next_cell();
                if self.tables.in_the_outermost() {
                    self.before_cell = self.story.paragraphs.len();
                }
                self.walk_nodes(&el.children);
                self.flush();
                if self.tables.in_the_outermost() && self.story.paragraphs.len() == self.before_cell
                {
                    self.story
                        .paragraphs
                        .push(ReadParagraph::new(self.tables.cell()));
                }
            }
            "div" | "section" | "article" | "main" | "figure" | "hr" => {
                self.flush();
                self.walk_nodes(&el.children);
                self.flush();
            }
            _ => self.walk_nodes(&el.children),
        }
    }
}

fn is_tracking_pixel(el: &Element) -> bool {
    el.attr("width").is_some_and(|w| w.trim() == "1")
        && el.attr("height").is_some_and(|h| h.trim() == "1")
}

struct Paragraph {
    read: ReadParagraph,
    space: Space,
}

enum Space {
    Dropped,
    Kept,
    Waiting,
}

impl Paragraph {
    fn of(read: ReadParagraph) -> Self {
        Self {
            read,
            space: Space::Dropped,
        }
    }

    fn words(&mut self, words: &str) {
        let mut out = String::with_capacity(words.len() + 1);
        for c in words.chars() {
            if matches!(c, ' ' | '\t' | '\n' | '\r') {
                if matches!(self.space, Space::Kept) {
                    self.space = Space::Waiting;
                }
                continue;
            }
            if matches!(self.space, Space::Waiting) {
                out.push(' ');
            }
            self.space = Space::Kept;
            match c {
                '\u{2011}' => out.push('-'),
                '\u{00AD}' => {}
                c => out.push(c),
            }
        }
        self.read.push(&out);
    }

    fn mark(&mut self, words: &str) {
        let prefix = if matches!(self.space, Space::Waiting) {
            " "
        } else {
            ""
        };
        self.read.push(&format!("{prefix}{words}"));
        self.space = Space::Kept;
    }
}

/// A realistic saved web page with site header/nav, sidebar, main article, image and footer,
/// for tests here and in other crates.
#[cfg(any(test, feature = "test-support"))]
pub fn sample_html(title: &str, paragraphs: &[&str]) -> Vec<u8> {
    let body: String = paragraphs.iter().map(|p| format!("<p>{p}</p>")).collect();
    format!(
        r#"<!doctype html>
<html lang="fr">
<head><meta charset="utf-8"><title>{title} | Archives</title></head>
<body>
<header><nav><a href="/">Accueil</a><a href="/about">À propos</a></nav></header>
<aside class="sidebar"><p>Articles récents</p></aside>
<main><article><h1>{title}</h1>{body}<figure><img src="photo.jpg" alt="Port"/></figure></article></main>
<footer><p>Mentions légales</p></footer>
</body>
</html>"#
    )
    .into_bytes()
}

#[cfg(test)]
mod tests;
