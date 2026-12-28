//! The XML of a Word file's parts, read event by event: its styles, and the paragraphs and notes
//! of a part, with what is said of each.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::written::xml::{attribute, words};
use crate::written::{NoteId, ReadParagraph, Story, Style, Styles, Tables};

/// Whether a property that is on or off is on: it is unless it says otherwise.
fn is_on(e: &BytesStart) -> bool {
    attribute(e, "val").is_none_or(|v| !matches!(v.as_str(), "0" | "false" | "off"))
}

fn left(e: &BytesStart) -> Option<i32> {
    attribute(e, "left")
        .or_else(|| attribute(e, "start"))?
        .parse()
        .ok()
}

pub(super) fn styles(xml: &[u8]) -> Result<Styles, String> {
    let mut reader = Reader::from_reader(xml);
    let mut out = Styles::default();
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

/// Where the reader stands among the tables and content controls open around it.
#[derive(Default)]
struct Around {
    tables: Tables,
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
            "tbl" => self.tables.opened(),
            "tr" => self.tables.next_row(),
            "tc" => self.tables.next_cell(),
            "sdt" => self.controls.push(false),
            "AlternateContent" => self.forms.push(false),
            _ => {}
        }
    }

    fn closed(&mut self, name: &str) {
        match name {
            "tbl" => self.tables.closed(),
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
/// tracked is left out, every form but the first of what is given in several, and the prompt of a
/// content control nobody filled. A part that ends before its elements do is refused: its last
/// words are missing.
pub(super) fn story(xml: &[u8], styles: &Styles) -> Result<Story, String> {
    const LEFT_OUT: [&str; 3] = ["del", "moveFrom", "pPrChange"];
    let mut reader = Reader::from_reader(xml);
    let mut out = Story::default();
    let mut open: Vec<ReadParagraph> = Vec::new();
    let mut note: Option<(NoteId, usize)> = None;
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
                    "p" if !empty => open.push(ReadParagraph::new(around.tables.cell())),
                    "p" => out
                        .paragraphs
                        .push(ReadParagraph::new(around.tables.cell())),
                    "pPr" => properties = !empty,
                    "showingPlcHdr" if is_on(&e) => around.prompts(),
                    "footnote" | "endnote" if !empty => {
                        // Those with a type are the lines Word draws above the notes.
                        let endnote = name == "endnote";
                        note = attribute(&e, "id")
                            .filter(|_| attribute(&e, "type").is_none_or(|t| t == "normal"))
                            .map(|id| (NoteId { endnote, id }, out.paragraphs.len()));
                    }
                    // A picture, or a chart; in the older markup, a picture or another program's
                    // object.
                    "pic" | "chart" | "imagedata" => out.unread.pictures += 1,
                    "commentReference" => out.unread.comments += 1,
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
                                        p.styled(styles, &id);
                                    }
                                }
                                "ind" => p.left = left(&e),
                                "numPr" => p.paragraph.list = true,
                                "footnoteReference" | "endnoteReference" => {
                                    if let Some(id) = attribute(&e, "id") {
                                        let endnote = name == "endnoteReference";
                                        p.call(NoteId { endnote, id });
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
                            let paragraphs = paragraphs.map(|p| p.paragraph).collect();
                            out.notes.insert(id, paragraphs);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}
