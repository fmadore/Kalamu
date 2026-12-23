//! A Word file read as a draft: paragraphs, footnotes and endnotes, with the styles and
//! indents that mark a quotation. Its XML is read directly, since `docx-rs` leaves the notes
//! out. The file is only ever read, in memory.

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::path::Path;

use kalamu_core::draft::{Draft, DraftNote, DraftParagraph};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use zip::ZipArchive;

use crate::MediaError;

/// The most one part of the file may unpack to: a long book's text is a few megabytes.
const MOST: u64 = 256 * 1024 * 1024;
/// How far in a paragraph stands before it is taken for set in, in twentieths of a point (half
/// a centimetre).
const SET_IN: i32 = 280;

/// Reads the Word file at `path` as a draft.
pub fn read_draft(path: &Path) -> Result<Draft, MediaError> {
    let failed = |message: String| MediaError::Read {
        path: path.display().to_string(),
        message,
    };
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("docx"))
    {
        return Err(MediaError::UnsupportedKind);
    }
    let bytes = std::fs::read(path).map_err(|e| failed(e.to_string()))?;
    draft(&bytes).map_err(failed)
}

fn draft(bytes: &[u8]) -> Result<Draft, String> {
    let mut file = ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let styles = match part(&mut file, "word/styles.xml")? {
        Some(xml) => styles(&xml)?,
        None => HashMap::new(),
    };
    let body = part(&mut file, "word/document.xml")?.ok_or("it holds no document")?;
    let body = story(&body, &styles)?;
    let mut out = Draft::default();
    // Each note is numbered by where the text calls it, whatever its id.
    let mut at: HashMap<(bool, String), usize> = HashMap::new();
    for (endnote, name) in [(false, "word/footnotes.xml"), (true, "word/endnotes.xml")] {
        let mut notes: HashMap<String, Vec<DraftParagraph>> = match part(&mut file, name)? {
            Some(xml) => story(&xml, &styles)?.notes.into_iter().collect(),
            None => continue,
        };
        let called = body
            .paragraphs
            .iter()
            .flat_map(|p| p.calls.iter())
            .filter(|c| c.endnote == endnote);
        let mut number = 0;
        for call in called {
            let Some(paragraphs) = notes.remove(&call.id) else {
                continue;
            };
            number += 1;
            at.insert((endnote, call.id.clone()), out.notes.len());
            out.notes.push(DraftNote {
                number,
                endnote,
                paragraphs,
            });
        }
    }
    out.paragraphs = body
        .paragraphs
        .into_iter()
        .map(|p| DraftParagraph {
            calls: p
                .calls
                .into_iter()
                .filter_map(|c| Some((c.at, *at.get(&(c.endnote, c.id))?)))
                .collect(),
            ..p.paragraph
        })
        .collect();
    Ok(out)
}

fn part(file: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<Option<Vec<u8>>, String> {
    let entry = match file.by_name(name) {
        Ok(entry) => entry,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut out = Vec::new();
    entry
        .take(MOST + 1)
        .read_to_end(&mut out)
        .map_err(|e| e.to_string())?;
    if out.len() as u64 > MOST {
        return Err(format!("{name} is too large"));
    }
    Ok(Some(out))
}

/// An attribute by its name without the prefix.
fn attribute(e: &BytesStart, name: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find_map(|a| (a.key.local_name().as_ref() == name).then(|| a.value.into_owned()))
}

#[derive(Debug, Clone, Default)]
struct Style {
    name: String,
    based_on: Option<String>,
    left: Option<i32>,
    list: bool,
}

/// What is said of a paragraph, by itself or by its style.
#[derive(Debug, Clone, Default)]
struct Said {
    name: String,
    left: i32,
    list: bool,
}

fn left(e: &BytesStart) -> Option<i32> {
    attribute(e, "left")
        .or_else(|| attribute(e, "start"))?
        .parse()
        .ok()
}

fn styles(xml: &[u8]) -> Result<HashMap<String, Style>, String> {
    let mut reader = Reader::from_reader(xml);
    let mut out = HashMap::new();
    let mut open: Option<(String, Style)> = None;
    let mut buffer = Vec::new();
    loop {
        match reader
            .read_event_into(&mut buffer)
            .map_err(|e| e.to_string())?
        {
            Event::Start(e) | Event::Empty(e) => {
                let name = e.local_name();
                if name.as_ref() == "style" {
                    open = attribute(&e, "styleId").map(|id| (id, Style::default()));
                } else if let Some((_, style)) = open.as_mut() {
                    match name.as_ref() {
                        "name" => style.name = attribute(&e, "val").unwrap_or_default(),
                        "basedOn" => style.based_on = attribute(&e, "val"),
                        "ind" => style.left = left(&e),
                        "numPr" => style.list = true,
                        _ => {}
                    }
                }
            }
            Event::End(e) if e.local_name().as_ref() == "style" => out.extend(open.take()),
            Event::Eof => return Ok(out),
            _ => {}
        }
        buffer.clear();
    }
}

/// What a style says, taking from the one it is based on what it leaves out.
fn said(styles: &HashMap<String, Style>, id: &str) -> Said {
    let mut out = Said::default();
    let mut left = None;
    let mut next = Some(id.to_string());
    // A style based on itself ends the chain as a long one does.
    for _ in 0..16 {
        let Some(style) = next.and_then(|id| styles.get(&id)) else {
            break;
        };
        // The first name that says something: *My quote*, based on *Quote*, is a quotation.
        out.name = format!("{} {}", out.name, style.name.to_lowercase());
        left = left.or(style.left);
        out.list |= style.list;
        next = style.based_on.clone();
    }
    out.left = left.unwrap_or_default();
    out
}

struct Call {
    at: usize,
    endnote: bool,
    id: String,
}

#[derive(Default)]
struct ReadParagraph {
    paragraph: DraftParagraph,
    calls: Vec<Call>,
    chars: usize,
    left: Option<i32>,
    said: Said,
}

impl ReadParagraph {
    fn push(&mut self, text: &str) {
        self.paragraph.text.push_str(text);
        self.chars += text.chars().count();
    }

    fn finished(mut self) -> Self {
        let has = |words: &[&str]| words.iter().any(|w| self.said.name.contains(w));
        self.paragraph.quotation = has(&["quot", "citation", "zitat", "block text"]);
        self.paragraph.heading = has(&["heading", "title", "toc "]);
        self.paragraph.bibliography = has(&["bibliograph", "literaturverzeichnis"]);
        self.paragraph.list |= self.said.list;
        self.paragraph.indented = self.left.unwrap_or(self.said.left) >= SET_IN;
        self
    }
}

#[derive(Default)]
struct Story {
    paragraphs: Vec<ReadParagraph>,
    /// The notes of a file of notes, by id.
    notes: Vec<(String, Vec<DraftParagraph>)>,
}

/// The paragraphs of a part of the file, or its notes. Text deleted or moved away with changes
/// tracked is left out, and the older copy Word keeps of a text box.
fn story(xml: &[u8], styles: &HashMap<String, Style>) -> Result<Story, String> {
    const LEFT_OUT: [&str; 4] = ["del", "moveFrom", "Fallback", "pPrChange"];
    let mut reader = Reader::from_reader(xml);
    let mut out = Story::default();
    let mut open: Vec<ReadParagraph> = Vec::new();
    let mut note: Option<(String, usize)> = None;
    let mut out_of: usize = 0;
    let mut text = false;
    let mut buffer = Vec::new();
    loop {
        let event = reader
            .read_event_into(&mut buffer)
            .map_err(|e| e.to_string())?;
        let empty = matches!(event, Event::Empty(_));
        match event {
            Event::Eof => return Ok(out),
            Event::Start(e) | Event::Empty(e) => {
                let name = e.local_name();
                let name = name.as_ref();
                if LEFT_OUT.contains(&name) {
                    out_of += usize::from(!empty);
                }
                if out_of > 0 {
                    buffer.clear();
                    continue;
                }
                match name {
                    "p" if !empty => open.push(ReadParagraph::default()),
                    "p" => out.paragraphs.push(ReadParagraph::default()),
                    "footnote" | "endnote" => {
                        // Those with a type are the lines Word draws above the notes.
                        note = attribute(&e, "id")
                            .filter(|_| attribute(&e, "type").is_none_or(|t| t == "normal"))
                            .map(|id| (id, out.paragraphs.len()));
                    }
                    _ => {
                        if let Some(p) = open.last_mut() {
                            match name {
                                "t" => text = !empty,
                                "tab" => p.push("\t"),
                                "br" | "cr" => p.push("\n"),
                                "noBreakHyphen" => p.push("-"),
                                "pStyle" => {
                                    if let Some(id) = attribute(&e, "val") {
                                        p.said = said(styles, &id);
                                    }
                                }
                                "ind" => p.left = left(&e),
                                "numPr" => p.paragraph.list = true,
                                "footnoteReference" | "endnoteReference" => {
                                    if let Some(id) = attribute(&e, "id") {
                                        p.calls.push(Call {
                                            at: p.chars,
                                            endnote: name == "endnoteReference",
                                            id,
                                        });
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            Event::Text(t) if text && out_of == 0 => {
                if let Some(p) = open.last_mut() {
                    p.push(&t);
                }
            }
            Event::GeneralRef(r) if text && out_of == 0 => {
                let c = match r.resolve_char_ref() {
                    Ok(Some(c)) => Some(c.to_string()),
                    _ => quick_xml::escape::resolve_predefined_entity(&r).map(str::to_string),
                };
                if let (Some(p), Some(c)) = (open.last_mut(), c) {
                    p.push(&c);
                }
            }
            Event::End(e) => {
                let name = e.local_name();
                let name = name.as_ref();
                if LEFT_OUT.contains(&name) {
                    out_of = out_of.saturating_sub(1);
                } else if out_of == 0 {
                    match name {
                        "t" => text = false,
                        "p" => {
                            if let Some(p) = open.pop() {
                                out.paragraphs.push(p.finished());
                            }
                        }
                        "footnote" | "endnote" => {
                            if let Some((id, from)) = note.take() {
                                let paragraphs = out.paragraphs.drain(from..);
                                out.notes
                                    .push((id, paragraphs.map(|p| p.paragraph).collect()));
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        buffer.clear();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::io::Write;

    /// A Word file of these parts, as Word writes them.
    fn word(parts: &[(&str, &str)]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, xml) in parts {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            write!(
                zip,
                r#"<?xml version="1.0" encoding="UTF-8"?><w:x xmlns:w="w" xmlns:mc="mc">{xml}</w:x>"#
            )
            .unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    const STYLES: &str = r#"
        <w:style w:styleId="Citation"><w:name w:val="Quote"/><w:pPr><w:ind w:left="720"/></w:pPr></w:style>
        <w:style w:styleId="Mine"><w:name w:val="Mine"/><w:basedOn w:val="Citation"/></w:style>
        <w:style w:styleId="Titre1"><w:name w:val="heading 1"/></w:style>"#;

    #[test]
    fn paragraphs_notes_and_what_marks_a_quotation_are_read() {
        let bytes = word(&[
            ("word/styles.xml", STYLES),
            (
                "word/document.xml",
                r#"<w:p><w:pPr><w:pStyle w:val="Titre1"/></w:pPr><w:r><w:t>Intro</w:t></w:r></w:p>
                <w:p><w:r><w:t xml:space="preserve">Il dit « oui &amp; non » </w:t></w:r>
                  <w:r><w:footnoteReference w:id="7"/></w:r><w:del><w:r><w:t>retiré</w:t></w:r></w:del>
                  <w:r><w:t>.</w:t></w:r></w:p>
                <w:p><w:pPr><w:pStyle w:val="Mine"/></w:pPr><w:r><w:t>Un bloc</w:t></w:r></w:p>
                <w:p><w:pPr><w:numPr/><w:ind w:left="900"/></w:pPr><w:r><w:t>Point</w:t></w:r></w:p>"#,
            ),
            (
                "word/footnotes.xml",
                r#"<w:footnote w:id="0" w:type="separator"><w:p><w:r><w:t>x</w:t></w:r></w:p></w:footnote>
                <w:footnote w:id="7"><w:p><w:r><w:t>Triaud, p. 23.</w:t></w:r></w:p></w:footnote>"#,
            ),
        ]);
        let draft = draft(&bytes).unwrap();
        let p = &draft.paragraphs;
        assert_eq!(p.len(), 4);
        assert!(p[0].heading);
        assert_eq!(p[1].text, "Il dit « oui & non » .");
        assert_eq!(p[1].calls, [(21, 0)]);
        assert!(p[2].quotation && p[2].indented);
        assert!(p[3].list && p[3].indented && !p[3].quotation);
        assert_eq!(draft.notes.len(), 1);
        assert_eq!(draft.notes[0].number, 1);
        assert_eq!(draft.notes[0].paragraphs[0].text, "Triaud, p. 23.");
    }

    #[test]
    fn a_file_that_is_not_word_is_refused() {
        assert!(draft(b"not a zip").is_err());
        assert!(draft(&word(&[("other.xml", "")])).is_err());
    }
}
