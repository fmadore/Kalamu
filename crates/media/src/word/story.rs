//! The XML of a Word file's parts, read event by event: its styles, and the paragraphs and notes
//! of a part, with what is said of each.

use std::borrow::Cow;
use std::collections::HashMap;

use kalamu_core::draft::DraftParagraph;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

/// How far in a paragraph stands before it is taken for set in, in twentieths of a point (half
/// a centimetre).
const SET_IN: i32 = 280;

/// An attribute by its name without the prefix.
pub(super) fn attribute(e: &BytesStart, name: &str) -> Option<String> {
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
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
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
    }
}

/// What a style says, taking from the one it is based on what it leaves out.
fn said_by(styles: &HashMap<String, Style>, id: &str) -> Said {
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
        self.said = Said::default();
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
    /// The contents given in several forms open (a text box, and the older copy of it Word
    /// keeps), each with whether one was read.
    forms: Vec<bool>,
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
            "AlternateContent" => self.forms.push(false),
            _ => {}
        }
    }

    fn closed(&mut self, name: &str) {
        match name {
            "tbl" => self.tables = self.tables.saturating_sub(1),
            "sdt" => {
                self.controls.pop();
            }
            "AlternateContent" => {
                self.forms.pop();
            }
            _ => {}
        }
    }

    /// Whether this is another form of what was just read: the first is the one shown.
    fn is_another_form(&mut self, name: &str) -> bool {
        matches!(name, "Choice" | "Fallback")
            && self
                .forms
                .last_mut()
                .is_some_and(|read| std::mem::replace(read, true))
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

/// The words an event holds, its line ends written one way.
fn words<'a>(event: &Event<'a>) -> Option<Cow<'a, str>> {
    match event {
        Event::Text(t) => Some(t.xml10_content()),
        Event::CData(t) => Some(t.xml10_content()),
        Event::GeneralRef(r) => match r.resolve_char_ref() {
            Ok(Some(c)) => Some(c.to_string().into()),
            _ => quick_xml::escape::resolve_predefined_entity(r).map(Cow::from),
        },
        _ => None,
    }
}

/// The paragraphs of a part of the file, or its notes. Text deleted or moved away with changes
/// tracked is left out, every form but the first of what is given in several, and the prompt of a
/// content control nobody filled. A part that ends before its elements do is refused: its last
/// words are missing.
pub(super) fn story(xml: &[u8], styles: &HashMap<String, Style>) -> Result<Story, String> {
    const LEFT_OUT: [&str; 3] = ["del", "moveFrom", "pPrChange"];
    let mut reader = Reader::from_reader(xml);
    let mut out = Story::default();
    let mut open: Vec<ReadParagraph> = Vec::new();
    let mut note: Option<(String, usize)> = None;
    let mut around = Around::default();
    // How deep the reader stands, and how deep what is left out began.
    let mut depth: usize = 0;
    let mut out_of: Option<usize> = None;
    // A paragraph's properties name its tab stops as its text names a tab.
    let mut properties = false;
    let mut text = false;
    loop {
        let event = reader.read_event().map_err(|e| e.to_string())?;
        let empty = matches!(event, Event::Empty(_));
        if text
            && out_of.is_none()
            && let Some(p) = open.last_mut()
            && let Some(words) = words(&event)
        {
            p.push(&words);
        }
        match event {
            Event::Eof if depth > 0 => return Err("it is cut short".to_string()),
            Event::Eof => return Ok(out),
            Event::Start(e) | Event::Empty(e) => {
                let name = e.local_name();
                let name = name.as_ref();
                depth += usize::from(!empty);
                if out_of.is_some() {
                    continue;
                }
                if LEFT_OUT.contains(&name) || around.is_another_form(name) {
                    out_of = (!empty).then_some(depth);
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
                    "footnote" | "endnote" if !empty => {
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
                                        p.said = said_by(styles, &id);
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
            Event::End(e) => {
                let closed = depth;
                depth = depth.saturating_sub(1);
                if let Some(from) = out_of {
                    out_of = (from != closed).then_some(from);
                    continue;
                }
                let name = e.local_name();
                let name = name.as_ref();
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
            _ => {}
        }
    }
}
