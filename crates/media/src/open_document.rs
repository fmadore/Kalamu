//! A text document of LibreOffice, OpenOffice and the programs that save as they do
//! (OpenDocument, `.odt`), read as a Word file is ([`crate::word`]): the same paragraphs, tables
//! and notes, so the same words whichever program saved them. The standard is
//! <https://docs.oasis-open.org/office/OpenDocument/v1.3/>.

mod story;
mod styles;

use quick_xml::Reader;
use quick_xml::events::Event;

use crate::written::zipped::Zipped;
use crate::written::{Styles, Written};

/// What an OpenDocument text says.
pub(crate) fn read(bytes: &[u8]) -> Result<Written, String> {
    let mut file = Zipped::of(bytes)?;
    if file.part("META-INF/manifest.xml")?.is_some_and(is_locked) {
        return Err("it is protected by a password".to_string());
    }
    let text = file.part("content.xml")?.ok_or("it holds no document")?;
    let mut known = Styles::default();
    if let Some(xml) = file.part("styles.xml")? {
        styles::read(&xml, "styles", &mut known)?;
    }
    // Those the program made itself, for the paragraphs set otherwise than their style says.
    styles::read(&text, "automatic-styles", &mut known)?;
    Ok(Written::of(story::read(&text, &known)?))
}

/// Whether the file's list of its parts says how to decipher them.
fn is_locked(manifest: Vec<u8>) -> bool {
    let mut reader = Reader::from_reader(&manifest[..]);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e) | Event::Empty(e))
                if e.local_name().as_ref() == "encryption-data" =>
            {
                return true;
            }
            Ok(Event::Eof) | Err(_) => return false,
            Ok(_) => {}
        }
    }
}

/// A file LibreOffice could have saved, with a paragraph for each line of `text`, the last one
/// calling a footnote that says `note` and holding a picture and a comment, for tests here and
/// in other crates.
#[cfg(any(test, feature = "test-support"))]
pub fn sample_odt(text: &str, note: &str) -> Vec<u8> {
    use quick_xml::escape::escape;
    const NAMES: [(&str, &str); 3] = [("office", "office"), ("text", "text"), ("draw", "drawing")];
    let names: String = NAMES
        .iter()
        .map(|(short, name)| {
            format!(r#" xmlns:{short}="urn:oasis:names:tc:opendocument:xmlns:{name}:1.0""#)
        })
        .collect();
    let (before, last) = text.rsplit_once('\n').unwrap_or(("", text));
    let before: String = before
        .lines()
        .map(|line| format!("<text:p>{}</text:p>", escape(line)))
        .collect();
    let content = format!(
        r#"<office:document-content{names}><office:body><office:text>{before}<text:p>{}<text:note
        text:note-class="footnote"><text:note-citation>1</text:note-citation><text:note-body><text:p>{}</text:p>
        </text:note-body></text:note><draw:frame><draw:image/></draw:frame><office:annotation><text:p>Relire</text:p>
        </office:annotation></text:p></office:text></office:body></office:document-content>"#,
        escape(last),
        escape(note)
    );
    zipped(&[("content.xml", content)]).unwrap_or_default()
}

/// A file of these parts, compressed.
#[cfg(any(test, feature = "test-support"))]
fn zipped(parts: &[(&str, String)]) -> std::io::Result<Vec<u8>> {
    let mut to = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, xml) in parts {
        let deflated = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        to.start_file(*name, deflated)?;
        std::io::Write::write_all(&mut to, xml.as_bytes())?;
    }
    Ok(to.finish()?.into_inner())
}

#[cfg(test)]
mod tests;
