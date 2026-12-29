//! TEI P5 (#37, its first stage): the text as the Text Encoding Initiative's tools read it,
//! made from what Kalamu holds and nothing else. No model is called and nothing is guessed: a
//! file a researcher goes on encoding in Oxygen, FairCopy or TEI Publisher.
//!
//! - The header says what the source is, in the researcher's own description of it, who read
//!   it (the provider and model, or the subtitle file it was imported from), what was corrected
//!   and reviewed, and how the text was encoded. A project's description of an interview (who speaks, their consent) stays out.
//! - A text read off pages is `<pb/>` at each page, `<p>` at each blank line and `<lb/>` at each
//!   line's end, the page's image named in `<facsimile>`. Where the engine placed every line
//!   and the text still reads line for line as it did, each line is a `<zone>` its `<lb/>`
//!   points to; otherwise none is, since a line's place would be a guess.
//! - A transcript with times is TEI's transcription of speech: `<u>` for each turn, its speaker
//!   in `<particDesc>` and its start and end on a `<timeline>`.
//! - The marks Kalamu's prompts ask for are TEI's own: `[illegible]` and `[inaudible 00:12:04]`
//!   are `<gap>`, `[Kpémé?]` is `<unclear>`, and Markdown's emphasis is `<hi>`. Any other
//!   bracket is the text's. A table a model wrote in HTML is a `<table>`.
//!
//! Validated against the TEI Consortium's `tei_all` schema (P5 4.12.0) when written; its tests
//! compare golden files that were.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use kalamu_core::{ExportDocument, ExportError, ExportFormat, Exporter, InputKind, PieceRef, Task};

use crate::emphasis::{Emphasis, emphasised};
use crate::html_table::{Stretch, stretches};
use crate::layout::{LaidPage, Layout, esc, esc_content};
use crate::timeline::{Said, said, timeline};

mod header;
mod table;

use header::header;
use table::table;

pub struct TeiExporter;

impl Exporter for TeiExporter {
    fn format(&self) -> ExportFormat {
        ExportFormat::Tei
    }

    fn supports(&self, task: Task) -> bool {
        task.formats().contains(&ExportFormat::Tei)
    }

    fn export(&self, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        let turns = turns(doc);
        let speakers = speakers(&turns);
        let pages = pages(doc);
        let mut x = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        x.push_str("<TEI xmlns=\"http://www.tei-c.org/ns/1.0\">\n");
        header(&mut x, doc, &speakers, !turns.is_empty());
        facsimile(&mut x, doc, &pages);
        match language(doc) {
            Some(code) => {
                let _ = writeln!(x, "  <text xml:lang=\"{}\">", esc(&code));
            }
            None => x.push_str("  <text>\n"),
        }
        if turns.is_empty() {
            x.push_str("    <body>\n");
            written(&mut x, doc, &pages);
        } else {
            spoken(&mut x, doc, &turns, &speakers);
        }
        x.push_str("    </body>\n  </text>\n</TEI>\n");
        Ok(x.into_bytes())
    }
}

/// The one language the text is in: the one asked for, or found when none was; none when there
/// are several, since nothing says which part is in which.
fn language(doc: &ExportDocument) -> Option<String> {
    match languages(doc).as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    }
}

fn languages(doc: &ExportDocument) -> Vec<String> {
    let asked = doc.provenance.languages.codes();
    let codes = if asked.is_empty() {
        &doc.provenance.detected_languages
    } else {
        asked
    };
    codes.iter().map(|c| c.as_str().to_string()).collect()
}

// The pages.

/// A page as the file shows it.
struct Page {
    number: u32,
    laid: Option<LaidPage>,
    /// Whether every line of the page's text is a line the engine placed.
    placed: bool,
}

/// The lines the engine placed on a page, in reading order: block, line and words.
fn placed_lines(laid: &LaidPage) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    for (b, region) in laid.regions.iter().enumerate() {
        for (l, line) in region.lines.iter().enumerate() {
            let words: Vec<&str> = line.words.iter().map(|w| w.text.trim()).collect();
            out.push((b, l, words.join(" ")));
        }
    }
    out.retain(|(_, _, words)| !words.trim().is_empty());
    out
}

fn squeezed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pages(doc: &ExportDocument) -> Vec<Page> {
    let mut texts: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for part in &doc.parts {
        if let PieceRef::Page { number, .. } = part.piece {
            texts.entry(number).or_default().extend(
                part.text
                    .lines()
                    .map(squeezed)
                    .filter(|line| !line.is_empty()),
            );
        }
    }
    // Places are a help, never a condition: a scan moved since, or an engine that reports none,
    // leaves a text without zones.
    let mut laid: BTreeMap<u32, LaidPage> = Layout::of(doc, "TEI")
        .map(|l| l.pages.into_iter().map(|p| (p.number, p)).collect())
        .unwrap_or_default();
    texts
        .into_iter()
        .map(|(number, lines)| {
            let laid = laid.remove(&number);
            let placed = laid.as_ref().is_some_and(|laid| {
                !laid.estimated()
                    && !lines.is_empty()
                    && placed_lines(laid)
                        .iter()
                        .map(|(_, _, words)| squeezed(words))
                        .eq(lines.iter().cloned())
            });
            Page {
                number,
                laid,
                placed,
            }
        })
        .collect()
}

fn zone_id(page: u32, block: usize, line: usize) -> String {
    format!("page_{page}_b{}_l{}", block + 1, line + 1)
}

/// The images the text was read from, a surface each. A page of a PDF is the PDF's file at that
/// page; a text file has none.
fn facsimile(x: &mut String, doc: &ExportDocument, pages: &[Page]) {
    let source = doc.layout_source();
    if pages.is_empty() || !matches!(source.kind, InputKind::Pdf | InputKind::Image) {
        return;
    }
    x.push_str("  <facsimile>\n");
    for page in pages {
        let n = page.number;
        let size = page.laid.as_ref().map_or(String::new(), |l| {
            format!(
                " ulx=\"0\" uly=\"0\" lrx=\"{}\" lry=\"{}\"",
                l.width, l.height
            )
        });
        let _ = writeln!(x, "    <surface xml:id=\"page_{n}\" n=\"{n}\"{size}>");
        let file = source
            .page_file(n)
            .map_or(source.file_name.as_str(), |(p, _)| p.file_name.as_str());
        let mut url = address(file);
        if source.kind == InputKind::Pdf {
            let _ = write!(url, "#page={n}");
        }
        let _ = writeln!(x, "      <graphic url=\"{}\"/>", esc(&url));
        if let (true, Some(laid)) = (page.placed, &page.laid) {
            for (b, l, _) in placed_lines(laid) {
                let line = &laid.regions[b].lines[l];
                let at = |fraction: f32, of: f32| (fraction * of).round().clamp(0.0, of);
                let _ = writeln!(
                    x,
                    "      <zone xml:id=\"{}\" type=\"line\" ulx=\"{}\" uly=\"{}\" lrx=\"{}\" lry=\"{}\"/>",
                    zone_id(n, b, l),
                    at(line.x, laid.width),
                    at(line.y, laid.height),
                    at(line.x + line.width, laid.width),
                    at(line.y + line.height, laid.height),
                );
            }
        }
        x.push_str("    </surface>\n");
    }
    x.push_str("  </facsimile>\n");
}

/// A file's name as a relative address: what a URI cannot hold written as `%20`.
fn address(name: &str) -> String {
    let mut out = String::new();
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// The text, page by page or whole.
fn written(x: &mut String, doc: &ExportDocument, pages: &[Page]) {
    let facsimiles = matches!(doc.layout_source().kind, InputKind::Pdf | InputKind::Image);
    let mut any = false;
    // Where the page's placed lines are up to: a spread's two halves share its page.
    let mut places: BTreeMap<u32, Places> = pages
        .iter()
        .filter(|p| p.placed)
        .filter_map(|p| Some((p.number, placed_lines(p.laid.as_ref()?).into_iter())))
        .collect();
    for part in &doc.parts {
        let mut placed = None;
        if let PieceRef::Page { number, .. } = part.piece {
            let label = doc
                .layout_source()
                .page_label(&part.piece)
                .unwrap_or_else(|| part.piece.label());
            let facs = if facsimiles {
                format!(" facs=\"#page_{number}\"")
            } else {
                String::new()
            };
            let _ = writeln!(x, "      <pb n=\"{}\"{facs}/>", esc(&label));
            placed = places.get_mut(&number).map(|places| (number, places));
        }
        if let Some(why) = &part.failed {
            unread(x, why);
            any = true;
            continue;
        }
        for stretch in stretches(&part.text) {
            match stretch {
                Stretch::Table(read) => {
                    any = true;
                    table(x, &read);
                }
                Stretch::Words(words) => {
                    for lines in paragraphs(words) {
                        any = true;
                        paragraph(x, &lines, &mut placed);
                    }
                }
            }
        }
    }
    // A body holds at least one paragraph.
    if !any {
        x.push_str("      <p/>\n");
    }
}

/// The lines the engine placed on a page that no line of the text has taken yet.
type Places = std::vec::IntoIter<(usize, usize, String)>;

/// A paragraph, each line under the last; on a page whose lines are `placed`, each at its own.
fn paragraph(x: &mut String, lines: &[&str], placed: &mut Option<(u32, &mut Places)>) {
    x.push_str("      <p>");
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            x.push('\n');
        }
        match placed.as_mut().and_then(|(n, l)| Some((*n, l.next()?))) {
            Some((page, (b, l, _))) => {
                let _ = write!(x, "<lb facs=\"#{}\"/>", zone_id(page, b, l));
            }
            None if i > 0 => x.push_str("<lb/>"),
            None => {}
        }
        x.push_str(&line_content(line));
    }
    x.push_str("</p>\n");
}

fn unread(x: &mut String, why: &str) {
    let _ = writeln!(
        x,
        "      <p><gap reason=\"unread\"><desc>{}</desc></gap></p>",
        esc_content(why)
    );
}

/// A text's paragraphs, cut at its blank lines, each its lines.
fn paragraphs(text: &str) -> Vec<Vec<&str>> {
    let mut out: Vec<Vec<&str>> = Vec::new();
    let mut open = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            open = false;
            continue;
        }
        match out.last_mut() {
            Some(paragraph) if open => paragraph.push(line),
            _ => out.push(vec![line]),
        }
        open = true;
    }
    out
}

/// A line's words with its emphasis and its marks as elements.
fn line_content(line: &str) -> String {
    let mut out = String::new();
    for stretch in emphasised(line) {
        match stretch.kind {
            Emphasis::Mark => {}
            Emphasis::Plain => out.push_str(&marked(stretch.text)),
            Emphasis::Italic => {
                let _ = write!(out, "<hi rend=\"italic\">{}</hi>", marked(stretch.text));
            }
            Emphasis::Bold => {
                let _ = write!(out, "<hi rend=\"bold\">{}</hi>", marked(stretch.text));
            }
        }
    }
    out
}

/// The marks the prompts ask for, as TEI writes them; any other bracket is left as it is.
fn marked(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let Some(end) = rest[open..].find(']') else {
            break;
        };
        let inside = &rest[open + 1..open + end];
        match mark(inside) {
            Some(element) => {
                out.push_str(&esc_content(&rest[..open]));
                out.push_str(&element);
                rest = &rest[open + end + 1..];
            }
            None => {
                out.push_str(&esc_content(&rest[..=open]));
                rest = &rest[open + 1..];
            }
        }
    }
    out.push_str(&esc_content(rest));
    out
}

fn mark(inside: &str) -> Option<String> {
    let words = inside.trim();
    let lower = words.to_lowercase();
    if lower == "illegible" {
        return Some("<gap reason=\"illegible\"/>".into());
    }
    if let Some(when) = lower.strip_prefix("inaudible") {
        let when = when.trim();
        if when.is_empty() {
            return Some("<gap reason=\"inaudible\"/>".into());
        }
        if when.chars().all(|c| c.is_ascii_digit() || c == ':') {
            return Some(format!(
                "<gap reason=\"inaudible\"><desc>{when}</desc></gap>"
            ));
        }
        return None;
    }
    let word = words.strip_suffix('?')?.trim_end();
    let said =
        !word.is_empty() && !word.contains(['[', '?']) && word.chars().any(char::is_alphanumeric);
    said.then(|| format!("<unclear>{}</unclear>", esc_content(word)))
}

// Speech.

/// The turns with their times, for a transcript and a translation that kept its lines, a part
/// whose words have none as one of them; no turn for a text without any time.
fn turns(doc: &ExportDocument) -> Vec<Said> {
    let timed = doc
        .parts
        .iter()
        .all(|p| !matches!(p.piece, PieceRef::Page { .. }));
    if timed
        && matches!(doc.task, Task::AudioTranscription | Task::Translation)
        && !timeline(doc).is_empty()
    {
        said(doc)
    } else {
        Vec::new()
    }
}

/// Who speaks, each once, in the order they first do.
fn speakers(turns: &[Said]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for speaker in turns.iter().filter_map(|t| t.speaker.as_deref()) {
        let speaker = speaker.trim();
        if !speaker.is_empty() && !out.iter().any(|s| s == speaker) {
            out.push(speaker.to_string());
        }
    }
    out
}

fn spoken(x: &mut String, doc: &ExportDocument, turns: &[Said], speakers: &[String]) {
    let mut times: Vec<u64> = turns
        .iter()
        .filter_map(|t| t.times)
        .flat_map(|(start, end)| [start, end])
        .collect();
    times.push(0);
    times.sort_unstable();
    times.dedup();
    let place: BTreeMap<u64, usize> = times.iter().enumerate().map(|(i, t)| (*t, i)).collect();
    x.push_str("    <timeline unit=\"s\" origin=\"#t0\">\n      <when xml:id=\"t0\"/>\n");
    for (i, time) in times.iter().enumerate().skip(1) {
        let _ = writeln!(
            x,
            "      <when xml:id=\"t{i}\" interval=\"{}.{:03}\" since=\"#t0\"/>",
            time / 1000,
            time % 1000
        );
    }
    x.push_str("    </timeline>\n    <body>\n");
    for turn in turns {
        let who = turn
            .speaker
            .as_deref()
            .and_then(|s| speakers.iter().position(|name| name == s.trim()))
            .map(|i| format!(" who=\"#speaker_{}\"", i + 1))
            .unwrap_or_default();
        let at = |time: u64| place.get(&time).copied().unwrap_or_default();
        let words: Vec<String> = turn
            .text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(line_content)
            .collect();
        let when = turn
            .times
            .map(|(start, end)| format!(" start=\"#t{}\" end=\"#t{}\"", at(start), at(end)))
            .unwrap_or_default();
        let _ = writeln!(x, "      <u{who}{when}>{}</u>", words.join(" "));
    }
    for part in &doc.parts {
        if let Some(why) = &part.failed {
            unread(x, &format!("{}: {why}", part.piece.label()));
        }
    }
}
