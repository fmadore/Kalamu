//! A text file's bytes read as words. Text is UTF-8 nearly everywhere now, but older Windows
//! programs saved it as Windows-1252 (*ANSI*, *Western European*), where each accent is one
//! byte that UTF-8 refuses: read as UTF-8, every `é` of such a file was lost before a model
//! or the researcher saw it.
//!
//! A mark at the start of the file settles it; otherwise UTF-8, and Windows-1252 for a file
//! whose accents are not UTF-8's. How a file is read is found once and kept with the job's source
//! ([`crate::SourceFile::read_as`]), which goes on being read so; it enters its cache keys and is
//! said in the provenance. The text a PDF carries is kept the same way, being read otherwise than
//! it once was.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How a text file, or the text of a PDF, is read, found when it is added.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TextReading {
    /// UTF-8; a stray byte that is not shows as `�`.
    Utf8,
    /// UTF-16, *Unicode* in older Windows programs, told by the mark the file starts with.
    Utf16,
    /// Windows-1252, as older Windows programs save Western European text.
    Windows1252,
    /// A Word file.
    Word,
    /// A Word file with what Kalamu did not read in one before it kept how a text is read:
    /// notes, text boxes, equations, tables in a table's cell, paragraphs in a content control,
    /// text moved with changes tracked, no-break hyphens.
    WordInFull,
    /// A file of LibreOffice, OpenOffice and the programs that save as they do (`.odt`).
    OpenDocument,
    /// A Rich Text Format file (`.rtf`), read with its paragraphs, tables and notes (#590).
    Rtf,
    /// An EPUB book (`.epub`), read chapter by chapter with its tables and notes (#590).
    Epub,
    /// A saved web page (`.html`, `.htm`), its main article text read without navigation Chrome (#590).
    Html,
    /// A PDF, the letters of its text read from where they stand on the page. Kalamu once took
    /// them in the order the file writes them: words ran together where it writes no space, and
    /// Arabic came from its last letter.
    PdfByPlace,
}

impl TextReading {
    /// A word processor's or structured text file, whose text holds one paragraph to a line and
    /// no blank line between two.
    pub fn a_paragraph_a_line(self) -> bool {
        matches!(
            self,
            Self::Word
                | Self::WordInFull
                | Self::OpenDocument
                | Self::Rtf
                | Self::Epub
                | Self::Html
        )
    }

    /// What the cache key and the provenance file say of it. `None` for what was read the same
    /// way before Kalamu kept it, whose keys stay as they were.
    pub fn step(self) -> Option<&'static str> {
        match self {
            Self::Utf8 | Self::Word => None,
            Self::Utf16 => Some("read_as_utf_16"),
            Self::Windows1252 => Some("read_as_windows_1252"),
            Self::WordInFull => Some("word_in_full"),
            Self::OpenDocument => Some("open_document"),
            Self::Rtf => Some("rtf"),
            Self::Epub => Some("epub"),
            Self::Html => Some("html"),
            Self::PdfByPlace => Some("pdf_text_by_place"),
        }
    }
}

/// How these bytes, a text file's, are read.
pub fn reading(bytes: &[u8]) -> TextReading {
    match bytes {
        [0xef, 0xbb, 0xbf, ..] => TextReading::Utf8,
        [0xff, 0xfe, ..] | [0xfe, 0xff, ..] => TextReading::Utf16,
        _ if is_utf8(bytes) => TextReading::Utf8,
        _ => TextReading::Windows1252,
    }
}

/// The text these bytes hold, read as they say.
pub fn read(bytes: &[u8]) -> String {
    read_as(bytes, reading(bytes))
}

/// The text these bytes hold, read so, without a byte-order mark.
pub fn read_as(bytes: &[u8], reading: TextReading) -> String {
    match reading {
        TextReading::Utf16 => utf16(bytes),
        TextReading::Windows1252 => bytes.iter().map(|&b| windows_1252(b)).collect(),
        TextReading::Utf8
        | TextReading::Word
        | TextReading::WordInFull
        | TextReading::OpenDocument
        | TextReading::Rtf
        | TextReading::Epub
        | TextReading::Html
        | TextReading::PdfByPlace => as_utf8(bytes),
    }
}

/// These bytes read as UTF-8 whatever they are, a byte-order mark left out and what is not
/// UTF-8 shown as `�`: as every text was read before Kalamu kept how one is.
pub fn as_utf8(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .trim_start_matches('\u{feff}')
        .to_string()
}

/// UTF-16's text, the order of its bytes told by the mark it starts with.
fn utf16(bytes: &[u8]) -> String {
    let (unit, bytes): (fn([u8; 2]) -> u16, _) = match bytes {
        [0xfe, 0xff, rest @ ..] => (u16::from_be_bytes, rest),
        [0xff, 0xfe, rest @ ..] => (u16::from_le_bytes, rest),
        _ => (u16::from_le_bytes, bytes),
    };
    let (pairs, _) = bytes.as_chunks::<2>();
    let units: Vec<u16> = pairs.iter().map(|&pair| unit(pair)).collect();
    String::from_utf16_lossy(&units)
}

/// Whether the bytes are UTF-8, all of them or most of what is not plain ASCII: a UTF-8 file
/// with a damaged letter here and there is not another encoding. In Windows-1252 an accent
/// followed by a plain letter is never valid, and two bytes that happen to be (`É` before a
/// closing quotation mark) are rare beside those. As many of one as of the other, a letter
/// of Western Europe settles it: its two bytes would be a capital `Â`, `Ã` or `Å` and a sign.
fn is_utf8(bytes: &[u8]) -> bool {
    let (mut letters, mut stray, mut western) = (0, 0, false);
    for chunk in bytes.utf8_chunks() {
        for c in chunk.valid().chars().filter(|c| !c.is_ascii()) {
            letters += 1;
            western |= matches!(c, '\u{80}'..='\u{ff}' | '\u{140}'..='\u{17f}');
        }
        stray += usize::from(!chunk.invalid().is_empty());
    }
    stray == 0 || stray < letters || (stray == letters && western)
}

/// The characters Windows-1252 has where Latin-1 has control codes, from `0x80`; the five it
/// leaves out are shown as unreadable.
const FROM_0X80: [char; 32] = [
    '€', '�', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '�', 'Ž', '�', //
    '�', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '�', 'ž', 'Ÿ',
];

fn windows_1252(byte: u8) -> char {
    match byte {
        0x80..=0x9f => FROM_0X80[usize::from(byte - 0x80)],
        _ => char::from(byte),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn both(bytes: &[u8]) -> (String, TextReading) {
        (read(bytes), reading(bytes))
    }

    #[test]
    fn utf_8_is_read_as_it_always_was() {
        let same = |bytes: &[u8], text: &str| {
            assert_eq!(both(bytes), (text.to_string(), TextReading::Utf8));
        };
        same(b"", "");
        same(b"plain", "plain");
        same("\u{feff}Né à Ségou".as_bytes(), "Né à Ségou");
        same("ƙauye, ẹ̀kọ́, الحج".as_bytes(), "ƙauye, ẹ̀kọ́, الحج");
        // Damaged here and there: still UTF-8, the damage left to be seen.
        same(b"N\xc3\xa9 \xc3\xa0 S\xc3\xa9gou\xe9", "Né à Ségou�");
        // One letter damaged and one whole.
        same(b"N\xc3\xa9 \xe0 Kita", "Né � Kita");
        same(b"\xc5\x93uvre d\xe9truite", "œuvre d�truite");
        // Its mark settles it, whatever the damage.
        same(b"\xef\xbb\xbfN\xe9 \xe0 S\xe9gou", "N� � S�gou");
    }

    #[test]
    fn windows_1252_keeps_accents_quotation_marks_and_dashes() {
        let (text, reading) =
            both(b"\x93L\x92\x9cuvre\x94 \x96 No\xebl, 5 \x80, na\xefve, Stra\xdfe, \xbfqu\xe9?");
        assert_eq!(text, "“L’œuvre” – Noël, 5 €, naïve, Straße, ¿qué?");
        assert_eq!(reading, TextReading::Windows1252);
        // Capitals before a closing quotation mark look like UTF-8, and are not.
        let text = read(b"\xabLIBERT\xc9\xbb, \xe9galit\xe9, fraternit\xe9");
        assert_eq!(text, "«LIBERTÉ», égalité, fraternité");
        assert_eq!(read(b"\xabLIBERT\xc9\xbb"), "«LIBERTÉ»");
        // One accent in the whole file is enough.
        assert_eq!(read(b"Traor\xe9"), "Traoré");
        assert_eq!(read(b"a\x81b"), "a�b");
    }

    #[test]
    fn utf_16_is_told_by_its_mark() {
        let text = "Né à Ségou 😀";
        let units = || text.encode_utf16();
        let little: Vec<u8> = units().flat_map(u16::to_le_bytes).collect();
        let big: Vec<u8> = units().flat_map(u16::to_be_bytes).collect();
        for wide in [
            [&[0xff, 0xfe], &little[..]].concat(),
            [&[0xfe, 0xff], &big[..]].concat(),
        ] {
            assert_eq!(both(&wide), (text.to_string(), TextReading::Utf16));
        }
        // A file kept as UTF-16 and cut to nothing since.
        for short in [&b""[..], b"\xff", b"\xff\xfe", b"\xff\xfeN"] {
            assert_eq!(read_as(short, TextReading::Utf16), "");
        }
    }

    #[test]
    fn only_what_is_read_otherwise_than_before_is_a_step() {
        assert_eq!(TextReading::Utf8.step(), None);
        assert_eq!(TextReading::Word.step(), None);
        assert_eq!(TextReading::WordInFull.step(), Some("word_in_full"));
        assert_eq!(TextReading::OpenDocument.step(), Some("open_document"));
        assert_eq!(TextReading::Rtf.step(), Some("rtf"));
        assert_eq!(TextReading::Epub.step(), Some("epub"));
        assert_eq!(TextReading::Html.step(), Some("html"));
        assert_eq!(TextReading::PdfByPlace.step(), Some("pdf_text_by_place"));
        assert_eq!(TextReading::Utf16.step(), Some("read_as_utf_16"));
        assert_eq!(
            TextReading::Windows1252.step(),
            Some("read_as_windows_1252")
        );
    }
}
