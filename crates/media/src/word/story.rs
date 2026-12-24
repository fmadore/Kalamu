//! The XML of a Word file's parts, read event by event: its styles, and the paragraphs and notes
//! of a part, with what is said of each.

use std::collections::HashMap;

use kalamu_core::draft::DraftParagraph;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

/// How far in a paragraph stands before it is taken for set in, in twentieths of a point (half
/// a centimetre).
const SET_IN: i32 = 280;

/// An attribute by its name without the prefix.
fn attribute(e: &BytesStart, name: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find_map(|a| (a.key.local_name().as_ref() == name).then(|| a.value.into_owned()))
}

/// Whether a property that is on or off is on: it is unless it says otherwise.
fn is_on(e: &BytesStart) -> bool {
    attribute(e, "val").is_none_or(|v| !matches!(v.as_str(), "0" | "false" | "off"))
}

#[derive(Debug, Clone, Default)]
pub(super) struct Style {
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

pub(super) fn styles(xml: &[u8]) -> Result<HashMap<String, Style>, String> {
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

/// Where a paragraph calls a note, in characters, and the note's id.
pub(super) struct Call {
    pub(super) at: usize,
    pub(super) endnote: bool,
    pub(super) id: String,
}

/// Where a paragraph stands in the outermost table that holds it: its row, counted over the
/// whole part, and its place in the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Cell {
    pub(super) row: usize,
    place: usize,
}

#[derive(Default)]
pub(super) struct ReadParagraph {
    pub(super) paragraph: DraftParagraph,
    pub(super) calls: Vec<Call>,
    pub(super) cell: Option<Cell>,
    chars: usize,
    left: Option<i32>,
    said: Said,
}

impl ReadParagraph {
    fn new(cell: Option<Cell>) -> Self {
        Self {
            cell,
            ..Self::default()
        }
    }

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
pub(super) struct Story {
    pub(super) paragraphs: Vec<ReadParagraph>,
    /// The notes of a part of notes, by id.
    pub(super) notes: Vec<(String, Vec<DraftParagraph>)>,
}

/// Where the reader stands among the tables and content controls open around it.
#[derive(Default)]
struct Around {
    tables: usize,
    row: usize,
    place: usize,
    /// The content controls open, each with whether it only shows its prompt (*Click here to
    /// enter text*), which nobody wrote.
    controls: Vec<bool>,
}

impl Around {
    fn opened(&mut self, name: &str) {
        match name {
            "tbl" => self.tables += 1,
            "tr" if self.tables == 1 => {
                self.row += 1;
                self.place = 0;
            }
            "tc" if self.tables == 1 => self.place += 1,
            "sdt" => self.controls.push(false),
            _ => {}
        }
    }

    fn closed(&mut self, name: &str) {
        match name {
            "tbl" => self.tables = self.tables.saturating_sub(1),
            "sdt" => {
                self.controls.pop();
            }
            _ => {}
        }
    }

    fn cell(&self) -> Option<Cell> {
        (self.tables > 0).then_some(Cell {
            row: self.row,
            place: self.place,
        })
    }

    /// The innermost content control only shows its prompt.
    fn prompts(&mut self) {
        if let Some(prompt) = self.controls.last_mut() {
            *prompt = true;
        }
    }

    fn in_a_prompt(&self) -> bool {
        self.controls.contains(&true)
    }
}

/// The paragraphs of a part of the file, or its notes. Text deleted or moved away with changes
/// tracked is left out, the older copy Word keeps of a text box, and the prompt of a content
/// control nobody filled.
pub(super) fn story(xml: &[u8], styles: &HashMap<String, Style>) -> Result<Story, String> {
    const LEFT_OUT: [&str; 4] = ["del", "moveFrom", "Fallback", "pPrChange"];
    let mut reader = Reader::from_reader(xml);
    let mut out = Story::default();
    let mut open: Vec<ReadParagraph> = Vec::new();
    let mut note: Option<(String, usize)> = None;
    let mut out_of: usize = 0;
    let mut around = Around::default();
    // A paragraph's properties name its tab stops as its text names a tab.
    let mut properties = false;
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
                if !empty {
                    around.opened(name);
                }
                match name {
                    "p" if !empty => open.push(ReadParagraph::new(around.cell())),
                    "p" => out.paragraphs.push(ReadParagraph::new(around.cell())),
                    "pPr" => properties = !empty,
                    "showingPlcHdr" if is_on(&e) => around.prompts(),
                    "footnote" | "endnote" => {
                        // Those with a type are the lines Word draws above the notes.
                        note = attribute(&e, "id")
                            .filter(|_| attribute(&e, "type").is_none_or(|t| t == "normal"))
                            .map(|id| (id, out.paragraphs.len()));
                    }
                    _ => {
                        if let Some(p) = open.last_mut() {
                            match name {
                                "t" => text = !empty && !around.in_a_prompt(),
                                "tab" if properties => {}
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
                    around.closed(name);
                    match name {
                        "t" => text = false,
                        "pPr" => properties = false,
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
