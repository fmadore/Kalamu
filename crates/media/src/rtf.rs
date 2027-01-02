//! Rich Text Format (`.rtf`) documents read in memory (#590): paragraphs, tables, footnotes
//! (`[^1]`), Unicode (`\uN`) and multi-script code pages (`\ansicpgN`, `\mac`, `\pc`), counting
//! pictures (`\pict`, `\object`) and margin annotations (`\annotation`) that are not read.

use encoding_rs::{Encoding, WINDOWS_1252};

use crate::written::{NoteId, ReadParagraph, Story, Tables, Written};

/// Destinations whose text is not part of the document body.
const SKIP_DESTINATIONS: &[&str] = &[
    "fonttbl",
    "colortbl",
    "stylesheet",
    "info",
    "header",
    "headerl",
    "headerr",
    "headerf",
    "footer",
    "footerl",
    "footerr",
    "footerf",
    "listtable",
    "listoverridetable",
    "revtbl",
    "rsidtbl",
    "generator",
    "datafield",
    "fldinst",
    "nonshppict",
    "xe",
    "tc",
    "bkmkstart",
    "bkmkend",
    "atnid",
    "atnauthor",
    "atndate",
    "atnref",
    "atrfstart",
    "atrfend",
    "pgdsctbl",
    "latentstyles",
    "datastore",
    "themedata",
    "colorschememapping",
    "mmathPr",
    "xmlnstbl",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dest {
    Body,
    Footnote,
    Skip,
}

#[derive(Clone, Copy)]
struct State {
    dest: Dest,
    uc: usize,
    left_indent: i32,
    in_table: bool,
    ignorable: bool,
    /// True when the very next control word may name a destination after `{` or `{\*`.
    at_group_start: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            dest: Dest::Body,
            uc: 1,
            left_indent: 0,
            in_table: false,
            ignorable: false,
            at_group_start: true,
        }
    }
}

/// What an RTF file says, as paragraphs, tables and notes.
pub(crate) fn read(bytes: &[u8]) -> Result<Written, String> {
    let input = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    let start = input
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .ok_or("it is empty")?;
    let input = &input[start..];
    if !input.starts_with(b"{\\rtf") {
        return Err("it is not an RTF document".to_string());
    }
    let mut reader = RtfReader::new(input);
    reader.parse()?;
    Ok(Written::of(reader.finish()))
}

struct RtfReader<'a> {
    bytes: &'a [u8],
    pos: usize,
    encoding: &'static Encoding,
    stack: Vec<State>,
    story: Story,
    tables: Tables,
    current: Option<ReadParagraph>,
    /// Active footnotes: `(note_id, paragraphs_start_index, saved_body_paragraph)`.
    open_notes: Vec<(NoteId, usize, Option<ReadParagraph>)>,
    note_seq: usize,
    /// Buffered hex bytes from `\'hh`, flushed together through `encoding` so multibyte
    /// codepages decode cleanly.
    hex_buf: Vec<u8>,
    /// Pending UTF-16 high surrogate from `\uN` waiting for its low surrogate.
    pending_surrogate: Option<u16>,
    /// Fallback characters left to skip after `\uN`.
    skip_chars: usize,
    /// True while inside a table row that has received cells.
    row_open: bool,
    /// Prevents double-counting `\pict` nested inside `\shppict` or `\object`.
    picture_depth: usize,
}

impl<'a> RtfReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            pos: 0,
            encoding: WINDOWS_1252,
            stack: Vec::new(),
            story: Story::default(),
            tables: Tables::default(),
            current: None,
            open_notes: Vec::new(),
            note_seq: 0,
            hex_buf: Vec::new(),
            pending_surrogate: None,
            skip_chars: 0,
            row_open: false,
            picture_depth: 0,
        }
    }

    fn state(&self) -> State {
        self.stack.last().copied().unwrap_or_default()
    }

    fn state_mut(&mut self) -> Option<&mut State> {
        self.stack.last_mut()
    }

    fn parse(&mut self) -> Result<(), String> {
        let mut depth: usize = 0;
        let mut saw_root = false;
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            match b {
                b'{' => {
                    self.flush_hex();
                    self.flush_surrogate();
                    self.pos += 1;
                    depth += 1;
                    saw_root = true;
                    let mut next = self.state();
                    next.ignorable = false;
                    next.at_group_start = true;
                    self.stack.push(next);
                }
                b'}' => {
                    self.flush_hex();
                    self.flush_surrogate();
                    self.pos += 1;
                    if depth == 0 {
                        return Err("its groups are unbalanced".to_string());
                    }
                    depth -= 1;
                    let popped = self.stack.pop().unwrap_or_default();
                    if self.picture_depth > depth {
                        self.picture_depth = 0;
                    }
                    // Closing a footnote group saves its paragraphs under its NoteId.
                    if popped.dest == Dest::Footnote && self.state().dest != Dest::Footnote {
                        self.finish_footnote();
                    }
                    if depth == 0 {
                        break;
                    }
                }
                b'\\' => {
                    self.pos += 1;
                    self.read_escape(depth)?;
                }
                b'\r' | b'\n' => {
                    self.pos += 1;
                }
                _ => {
                    self.pos += 1;
                    if self.skip_chars > 0 {
                        self.skip_chars -= 1;
                        continue;
                    }
                    if self.state().dest == Dest::Skip {
                        continue;
                    }
                    if let Some(st) = self.state_mut() {
                        st.at_group_start = false;
                    }
                    self.flush_surrogate();
                    if b < 0x80 {
                        self.flush_hex();
                        self.push_char(b as char);
                    } else {
                        self.hex_buf.push(b);
                    }
                }
            }
        }
        if !saw_root || depth != 0 {
            return Err("it is cut short".to_string());
        }
        Ok(())
    }

    fn read_escape(&mut self, depth: usize) -> Result<(), String> {
        let Some(&b) = self.bytes.get(self.pos) else {
            return Err("it is cut short".to_string());
        };
        if !b.is_ascii_alphabetic() {
            self.pos += 1;
            match b {
                b'*' => {
                    if let Some(st) = self.state_mut() {
                        st.ignorable = true;
                    }
                }
                b'\'' => {
                    if self.pos + 2 <= self.bytes.len()
                        && let Ok(hex_str) =
                            std::str::from_utf8(&self.bytes[self.pos..self.pos + 2])
                        && let Ok(byte) = u8::from_str_radix(hex_str, 16)
                    {
                        self.pos += 2;
                        if self.skip_chars > 0 {
                            self.skip_chars -= 1;
                        } else if self.state().dest != Dest::Skip {
                            self.flush_surrogate();
                            self.hex_buf.push(byte);
                        }
                    }
                }
                b'\\' | b'{' | b'}' => {
                    if self.skip_chars > 0 {
                        self.skip_chars -= 1;
                    } else if self.state().dest != Dest::Skip {
                        self.flush_hex();
                        self.flush_surrogate();
                        self.push_char(b as char);
                    }
                }
                b'~' => self.emit_special('\u{00A0}'),
                b'_' => self.emit_special('-'),
                b'-' => {}
                b'\r' | b'\n' => self.end_paragraph(),
                _ => {}
            }
            return Ok(());
        }

        let word_start = self.pos;
        while self
            .bytes
            .get(self.pos)
            .is_some_and(u8::is_ascii_alphabetic)
        {
            self.pos += 1;
        }
        let word = std::str::from_utf8(&self.bytes[word_start..self.pos]).unwrap_or("");
        let param = self.read_param();
        // A single space delimiter following a control word is consumed by RTF.
        if self.bytes.get(self.pos) == Some(&b' ') {
            self.pos += 1;
        }
        self.handle_word(word, param, depth);
        Ok(())
    }

    fn read_param(&mut self) -> Option<i32> {
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        let digits = self.pos;
        while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
            self.pos += 1;
        }
        if self.pos == digits {
            self.pos = start;
            return None;
        }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .ok()
            .and_then(|s| s.parse().ok())
    }

    fn handle_word(&mut self, word: &str, param: Option<i32>, depth: usize) {
        let st = self.state();
        if word == "ansicpg"
            && let Some(cp) = param
            && let Some(enc) = codepage_encoding(cp)
        {
            self.encoding = enc;
            return;
        }
        match word {
            "mac" => {
                self.encoding = encoding_rs::MACINTOSH;
                return;
            }
            "pc" | "pca" | "ansi" => {
                self.encoding = WINDOWS_1252;
                return;
            }
            "uc" => {
                if let Some(n) = param
                    && n >= 0
                    && let Some(st) = self.state_mut()
                {
                    st.uc = (n as usize).min(16);
                }
                return;
            }
            _ => {}
        }

        // Destination words immediately after `{` or `{\*`.
        if st.at_group_start {
            if let Some(cur) = self.state_mut() {
                cur.at_group_start = false;
            }
            if word == "footnote" && st.dest == Dest::Body {
                self.start_footnote();
                return;
            }
            if word == "annotation" && st.dest != Dest::Skip {
                self.story.unread.comments += 1;
                if let Some(cur) = self.state_mut() {
                    cur.dest = Dest::Skip;
                }
                return;
            }
            if matches!(word, "pict" | "shppict" | "object") && st.dest != Dest::Skip {
                if self.picture_depth == 0 {
                    self.story.unread.pictures += 1;
                    self.picture_depth = depth;
                }
                if word == "pict"
                    && let Some(cur) = self.state_mut()
                {
                    cur.dest = Dest::Skip;
                }
                return;
            }
            if SKIP_DESTINATIONS.contains(&word) {
                if let Some(cur) = self.state_mut() {
                    cur.dest = Dest::Skip;
                }
                return;
            }
            if st.ignorable && !matches!(word, "shppict" | "fldinst" | "fldrslt") {
                if let Some(cur) = self.state_mut() {
                    cur.dest = Dest::Skip;
                }
                return;
            }
        }

        if self.state().dest == Dest::Skip {
            return;
        }

        match word {
            "ftnalt" => {
                if let Some((note, _, saved)) = self.open_notes.last_mut() {
                    note.endnote = true;
                    if let Some(para) = saved.as_mut()
                        && let Some((_, called)) = para.calls.last_mut()
                        && called.id == note.id
                    {
                        called.endnote = true;
                    }
                }
            }
            "u" => {
                if let Some(code) = param {
                    self.flush_hex();
                    let unit = if code < 0 {
                        (code + 65536) as u16
                    } else {
                        code as u16
                    };
                    self.emit_utf16_unit(unit);
                    self.skip_chars = self.state().uc;
                }
            }
            "par" => self.end_paragraph(),
            "line" => self.emit_special('\n'),
            "tab" => self.emit_special('\t'),
            "emdash" => self.emit_special('\u{2014}'),
            "endash" => self.emit_special('\u{2013}'),
            "lquote" => self.emit_special('\u{2018}'),
            "rquote" => self.emit_special('\u{2019}'),
            "ldblquote" => self.emit_special('\u{201C}'),
            "rdblquote" => self.emit_special('\u{201D}'),
            "bullet" => self.emit_special('\u{2022}'),
            "pard" => {
                if let Some(cur) = self.state_mut() {
                    cur.left_indent = 0;
                    cur.in_table = false;
                }
            }
            "li" => {
                if let Some(n) = param
                    && let Some(cur) = self.state_mut()
                {
                    cur.left_indent = n;
                }
            }
            "intbl" => {
                if let Some(cur) = self.state_mut() {
                    cur.in_table = true;
                }
                if !self.row_open {
                    self.tables.opened();
                    self.tables.next_row();
                    self.tables.next_cell();
                    self.row_open = true;
                }
            }
            "cell" => {
                self.flush_hex();
                self.flush_surrogate();
                if !self.row_open {
                    self.tables.opened();
                    self.tables.next_row();
                    self.tables.next_cell();
                    self.row_open = true;
                }
                let p = self
                    .current
                    .take()
                    .unwrap_or_else(|| ReadParagraph::new(self.tables.cell()));
                self.story.paragraphs.push(p.finished());
                self.tables.next_cell();
            }
            "row" => {
                self.flush_hex();
                self.flush_surrogate();
                if self.row_open {
                    self.tables.closed();
                    self.row_open = false;
                }
            }
            "chftn" => {
                // Automatic footnote marker symbol: Kalamu emits `[^1]` at the note call instead.
            }
            _ => {}
        }
    }

    fn start_footnote(&mut self) {
        self.flush_hex();
        self.flush_surrogate();
        self.note_seq += 1;
        let note = NoteId {
            endnote: false,
            id: self.note_seq.to_string(),
        };
        let para = self.ensure_paragraph();
        para.call(note.clone());
        let saved = self.current.take();
        let from = self.story.paragraphs.len();
        self.open_notes.push((note, from, saved));
        if let Some(cur) = self.state_mut() {
            cur.dest = Dest::Footnote;
        }
    }

    fn finish_footnote(&mut self) {
        if let Some(p) = self.current.take()
            && !p.paragraph.text.trim().is_empty()
        {
            self.story.paragraphs.push(p.finished());
        }
        if let Some((note, from, saved)) = self.open_notes.pop() {
            let paragraphs = self
                .story
                .paragraphs
                .drain(from..)
                .map(|mut p| {
                    p.paragraph.text = p.paragraph.text.trim().to_string();
                    p.paragraph
                })
                .filter(|p| !p.text.is_empty())
                .collect();
            self.story.notes.insert(note, paragraphs);
            self.current = saved;
        }
    }

    fn end_paragraph(&mut self) {
        self.flush_hex();
        self.flush_surrogate();
        if let Some(mut p) = self.current.take() {
            p.paragraph.text = p.paragraph.text.trim_end().to_string();
            if !p.paragraph.text.is_empty() || !p.calls.is_empty() {
                self.story.paragraphs.push(p.finished());
            }
        }
    }

    fn ensure_paragraph(&mut self) -> &mut ReadParagraph {
        let cell = self.row_open.then(|| self.tables.cell()).flatten();
        let indent = self.state().left_indent;
        self.current.get_or_insert_with(|| {
            let mut p = ReadParagraph::new(cell);
            if indent > 0 {
                p.left = Some(indent);
            }
            p
        })
    }

    fn emit_special(&mut self, c: char) {
        if self.skip_chars > 0 {
            self.skip_chars -= 1;
            return;
        }
        if self.state().dest == Dest::Skip {
            return;
        }
        self.flush_hex();
        self.flush_surrogate();
        self.push_char(c);
    }

    fn emit_utf16_unit(&mut self, unit: u16) {
        if (0xD800..=0xDBFF).contains(&unit) {
            self.flush_surrogate();
            self.pending_surrogate = Some(unit);
            return;
        }
        if (0xDC00..=0xDFFF).contains(&unit)
            && let Some(high) = self.pending_surrogate.take()
        {
            let scalar =
                0x10000 + (((u32::from(high) - 0xD800) << 10) | (u32::from(unit) - 0xDC00));
            if let Some(c) = char::from_u32(scalar) {
                self.push_char(c);
            }
            return;
        }
        self.flush_surrogate();
        if let Some(c) = char::from_u32(u32::from(unit)) {
            self.push_char(c);
        }
    }

    fn flush_surrogate(&mut self) {
        if self.pending_surrogate.take().is_some() {
            self.push_char('\u{FFFD}');
        }
    }

    fn flush_hex(&mut self) {
        if self.hex_buf.is_empty() {
            return;
        }
        let bytes = std::mem::take(&mut self.hex_buf);
        let (decoded, _, _) = self.encoding.decode(&bytes);
        if self.state().dest != Dest::Skip {
            for c in decoded.chars() {
                self.push_char(c);
            }
        }
    }

    fn push_char(&mut self, c: char) {
        let mut buf = [0u8; 4];
        let s = c.encode_utf8(&mut buf);
        self.ensure_paragraph().push(s);
    }

    fn finish(mut self) -> Story {
        self.end_paragraph();
        if self.row_open {
            self.tables.closed();
        }
        self.story
    }
}

fn codepage_encoding(cp: i32) -> Option<&'static Encoding> {
    Some(match cp {
        874 => encoding_rs::WINDOWS_874,
        932 => encoding_rs::SHIFT_JIS,
        936 => encoding_rs::GBK,
        949 => encoding_rs::EUC_KR,
        950 => encoding_rs::BIG5,
        1250 => encoding_rs::WINDOWS_1250,
        1251 => encoding_rs::WINDOWS_1251,
        1252 => encoding_rs::WINDOWS_1252,
        1253 => encoding_rs::WINDOWS_1253,
        1254 => encoding_rs::WINDOWS_1254,
        1255 => encoding_rs::WINDOWS_1255,
        1256 => encoding_rs::WINDOWS_1256,
        1257 => encoding_rs::WINDOWS_1257,
        1258 => encoding_rs::WINDOWS_1258,
        10000 => encoding_rs::MACINTOSH,
        65001 => encoding_rs::UTF_8,
        _ => return None,
    })
}

/// An RTF file with a paragraph per line of `text`, the last one calling a footnote `note`, plus
/// one embedded picture and one annotation, for tests here and in other crates.
#[cfg(any(test, feature = "test-support"))]
pub fn sample_rtf(text: &str, note: &str) -> Vec<u8> {
    let escape = |s: &str| {
        let mut out = String::new();
        for c in s.chars() {
            match c {
                '\\' | '{' | '}' => {
                    out.push('\\');
                    out.push(c);
                }
                c if c.is_ascii() => out.push(c),
                c => {
                    let mut units = [0u16; 2];
                    for unit in c.encode_utf16(&mut units) {
                        let signed = *unit as i16;
                        out.push_str(&format!("\\u{signed}?"));
                    }
                }
            }
        }
        out
    };
    let (before, last) = text.rsplit_once('\n').unwrap_or(("", text));
    let mut body = String::new();
    for line in before.lines() {
        body.push_str(&escape(line));
        body.push_str("\\par\n");
    }
    body.push_str(&escape(last));
    if !note.is_empty() {
        body.push_str(&format!("{{\\footnote\\pard\\plain {}}}", escape(note)));
    }
    body.push_str("{\\pict\\pngblip 89504e47}");
    body.push_str("{\\*\\annotation\\pard\\plain Relire}");
    format!("{{\\rtf1\\ansi\\ansicpg1252\\uc1\\pard {body}\\par}}").into_bytes()
}

#[cfg(test)]
mod tests;
