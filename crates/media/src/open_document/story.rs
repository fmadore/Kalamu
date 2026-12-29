//! The text of an OpenDocument file read event by event: its paragraphs and its notes, with what
//! is said of each, and what the file holds beside words.

use std::borrow::Cow;

use quick_xml::NsReader;
use quick_xml::events::{BytesStart, Event};
use quick_xml::name::{Namespace, ResolveResult};

use crate::written::xml::{attribute, words};
use crate::written::{NoteId, ReadParagraph, Story, Styles, Tables};

/// The most spaces read where the file says how many there are: more than a line holds, and few
/// enough for a file that says any number.
const MOST_SPACES: usize = 1_000;

/// The paragraphs of the file's text, and its notes. What is not of the text as it now reads is
/// left out: what was deleted with changes tracked, comments, a note's own mark, the number a
/// list or a title is given, the prompt of a field nobody filled. A file that ends before its
/// elements do is refused: its last words are missing.
pub(super) fn read(xml: &[u8], styles: &Styles) -> Result<Story, String> {
    let mut reader = NsReader::from_reader(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut text = Text::new(styles);
    // How deep the reader stands, and how deep what is left out began.
    let mut depth: usize = 0;
    let mut out_of: Option<usize> = None;
    loop {
        let (namespace, event) = reader.read_resolved_event().map_err(|e| e.to_string())?;
        let vocabulary = vocabulary(namespace);
        match event {
            Event::Start(e) => {
                depth += 1;
                if out_of.is_none() && !text.opened(vocabulary, e.local_name().as_ref(), &e) {
                    out_of = Some(depth);
                }
            }
            Event::End(e) => {
                match out_of {
                    None => text.closed(vocabulary, e.local_name().as_ref()),
                    Some(from) => out_of = (from != depth).then_some(from),
                }
                depth = depth.saturating_sub(1);
            }
            Event::Eof if depth > 0 => return Err("it is cut short".to_string()),
            Event::Eof if !text.found => return Err("it holds no document".to_string()),
            Event::Eof => return Ok(text.story),
            event => {
                if out_of.is_none()
                    && let Some(words) = words(&event)
                    && let Some(paragraph) = text.paragraph()
                {
                    paragraph.words(&words);
                }
            }
        }
    }
}

/// The standard's vocabulary an element is from, by the short name it is usually given: a file
/// may give it another.
fn vocabulary(namespace: ResolveResult) -> &'static str {
    let ResolveResult::Bound(Namespace(name)) = namespace else {
        return "";
    };
    match name {
        "urn:oasis:names:tc:opendocument:xmlns:office:1.0" => "office",
        "urn:oasis:names:tc:opendocument:xmlns:text:1.0" => "text",
        "urn:oasis:names:tc:opendocument:xmlns:table:1.0" => "table",
        "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" => "draw",
        // What LibreOffice adds to the standard before the standard has it.
        "urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" => "loext",
        _ => "",
    }
}

/// Where the reader stands in the file's text, and what was read of it.
struct Text<'a> {
    styles: &'a Styles,
    story: Story,
    /// Whether the file holds a text: one that is another program's sheet or slides does not.
    found: bool,
    /// The paragraphs open, the innermost last. None stands for what a paragraph holds that is
    /// none of its words: a drawing, or a note.
    open: Vec<Option<Paragraph>>,
    /// The notes open, each with how many paragraphs were read before it.
    notes: Vec<(NoteId, usize)>,
    /// How many notes were called: they are named by it, since a file may give two one name.
    called: usize,
    tables: Tables,
    /// How many paragraphs were read before the cell of the outermost table that is open.
    before_cell: usize,
    /// The frames open, each with whether what it shows was counted.
    frames: Vec<bool>,
    lists: usize,
    /// The tables of contents and other indexes open around the reader.
    indexes: usize,
    bibliographies: usize,
}

impl<'a> Text<'a> {
    fn new(styles: &'a Styles) -> Self {
        Self {
            styles,
            story: Story::default(),
            found: false,
            open: Vec::new(),
            notes: Vec::new(),
            called: 0,
            tables: Tables::default(),
            before_cell: 0,
            frames: Vec::new(),
            lists: 0,
            indexes: 0,
            bibliographies: 0,
        }
    }

    /// The paragraph the words that come are of.
    fn paragraph(&mut self) -> Option<&mut Paragraph> {
        self.open.last_mut()?.as_mut()
    }

    /// An element begins; `false` when nothing in it is of the text.
    fn opened(&mut self, vocabulary: &str, name: &str, e: &BytesStart) -> bool {
        match (vocabulary, name) {
            ("office", "text") => self.found = true,
            ("office", "annotation") => {
                self.story.unread.comments += 1;
                return false;
            }
            ("text", "tracked-changes" | "note-citation" | "number" | "placeholder") => {
                return false;
            }
            ("loext", "content-control")
                if attribute(e, "showing-place-holder").as_deref() == Some("true") =>
            {
                return false;
            }
            ("text", "p" | "h") => {
                let mut read = ReadParagraph::new(self.tables.cell());
                if let Some(style) = attribute(e, "style-name") {
                    read.styled(self.styles, &style);
                }
                read.paragraph.heading = name == "h" || self.indexes > 0;
                read.paragraph.bibliography = self.bibliographies > 0;
                read.paragraph.list = self.lists > 0;
                self.open.push(Some(Paragraph::of(read)));
            }
            ("text", "s") => {
                let spaces = attribute(e, "c").and_then(|n| n.parse().ok()).unwrap_or(1);
                self.mark(&" ".repeat(MOST_SPACES.min(spaces)));
            }
            ("text", "tab") => self.mark("\t"),
            ("text", "line-break") => self.mark("\n"),
            ("text", "note") => {
                self.called += 1;
                let note = NoteId {
                    endnote: attribute(e, "note-class").as_deref() == Some("endnote"),
                    id: self.called.to_string(),
                };
                if let Some(paragraph) = self.paragraph() {
                    paragraph.mark("");
                    paragraph.read.call(note.clone());
                }
                self.notes.push((note, self.story.paragraphs.len()));
                self.open.push(None);
            }
            ("text", "list" | "numbered-paragraph") => self.lists += 1,
            ("text", "bibliography") => self.bibliographies += 1,
            ("text", name) if is_index(name) => self.indexes += 1,
            ("table", "table") => self.tables.opened(),
            ("table", "table-row") => self.tables.next_row(),
            ("table", "table-cell" | "covered-table-cell") => {
                self.tables.next_cell();
                if self.tables.in_the_outermost() {
                    self.before_cell = self.story.paragraphs.len();
                }
            }
            ("draw", "object" | "object-ole") => {
                self.shown();
                return false;
            }
            ("draw", _) => {
                match name {
                    "frame" => self.frames.push(false),
                    "image" | "plugin" => self.shown(),
                    _ => {}
                }
                self.open.push(None);
            }
            _ => {}
        }
        true
    }

    /// An element that was not left out ends.
    fn closed(&mut self, vocabulary: &str, name: &str) {
        match (vocabulary, name) {
            ("text", "p" | "h") => {
                if let Some(Some(paragraph)) = self.open.pop() {
                    self.story.paragraphs.push(paragraph.read.finished());
                }
            }
            ("text", "note") => {
                self.open.pop();
                if let Some((note, from)) = self.notes.pop() {
                    let paragraphs = self.story.paragraphs.drain(from..);
                    let paragraphs = paragraphs.map(|p| p.paragraph).collect();
                    self.story.notes.insert(note, paragraphs);
                }
            }
            ("text", "list" | "numbered-paragraph") => self.lists -= 1,
            ("text", "bibliography") => self.bibliographies -= 1,
            ("text", name) if is_index(name) => self.indexes -= 1,
            ("table", "table") => self.tables.closed(),
            // One with no paragraph, or covered by those it was merged with: the cells after it
            // stay in their columns.
            ("table", "table-cell" | "covered-table-cell")
                if self.tables.in_the_outermost()
                    && self.story.paragraphs.len() == self.before_cell =>
            {
                let empty = ReadParagraph::new(self.tables.cell());
                self.story.paragraphs.push(empty);
            }
            ("draw", _) => {
                if name == "frame" {
                    self.frames.pop();
                }
                self.open.pop();
            }
            _ => {}
        }
    }

    /// What an element stands for in the words of its paragraph.
    fn mark(&mut self, words: &str) {
        if let Some(paragraph) = self.paragraph() {
            paragraph.mark(words);
        }
    }

    /// A picture or an object, counted once for the frame it is in: an object comes with a
    /// picture of itself, and a drawing with a copy of it in an older form.
    fn shown(&mut self) {
        let counted = self.frames.last_mut();
        if !counted.is_some_and(|counted| std::mem::replace(counted, true)) {
            self.story.unread.pictures += 1;
        }
    }
}

/// A table of contents, a list of figures and the like: titles, not the text's own words.
fn is_index(name: &str) -> bool {
    matches!(
        name,
        "table-of-content"
            | "illustration-index"
            | "table-index"
            | "object-index"
            | "user-index"
            | "alphabetical-index"
    )
}

/// A paragraph being read. Spaces, tabs and line ends that follow one another in the file are
/// one space, and none at the paragraph's start or end: more of them are said by elements.
struct Paragraph {
    read: ReadParagraph,
    space: Space,
}

enum Space {
    /// Those that come are not of the text.
    Dropped,
    /// The next one is.
    Kept,
    /// One came, and is of the text when something follows it.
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
            // The hyphens a word processor treats apart, read as in a Word file: one that keeps
            // its line is a hyphen, one shown only at a line's end none.
            match c {
                '\u{2011}' => out.push('-'),
                '\u{ad}' => {}
                c => out.push(c),
            }
        }
        self.read.push(&out);
    }

    /// Something that is not a letter comes, `words` standing for it.
    fn mark(&mut self, words: &str) {
        let waiting = matches!(self.space, Space::Waiting);
        let before: Cow<str> = if waiting { " ".into() } else { "".into() };
        self.read.push(&(before + words));
        self.space = Space::Kept;
    }
}
