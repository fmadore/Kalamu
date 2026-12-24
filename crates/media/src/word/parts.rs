//! The parts of a Word file that hold its words, unpacked. They are found as Word finds them, by
//! what the file says of each: the main one is `word/document2.xml` in some.

use std::io::{Cursor, Read};

use quick_xml::Reader;
use quick_xml::events::Event;
use zip::ZipArchive;

use super::story::attribute;

/// The most one part of the file may unpack to: a long book's text is a few megabytes.
const MOST: u64 = 64 * 1024 * 1024;

pub(super) struct Parts {
    /// The text itself.
    pub(super) body: Vec<u8>,
    pub(super) styles: Option<Vec<u8>>,
    pub(super) footnotes: Option<Vec<u8>>,
    pub(super) endnotes: Option<Vec<u8>>,
}

impl Parts {
    pub(super) fn of(bytes: &[u8]) -> Result<Self, String> {
        let mut file = ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
        let main = Relations::of(&mut file, "", "_rels/.rels")?
            .target("officeDocument")
            .unwrap_or_else(|| "word/document.xml".to_string());
        let body = part(&mut file, &main)?.ok_or("it holds no document")?;
        let (folder, name) = main.rsplit_once('/').unwrap_or(("", &main));
        let theirs = Relations::of(&mut file, folder, &format!("{folder}/_rels/{name}.rels"))?;
        let mut beside = |kind: &str| {
            let path = theirs
                .target(kind)
                .unwrap_or_else(|| format!("{folder}/{kind}.xml"));
            part(&mut file, &path)
        };
        Ok(Self {
            styles: beside("styles")?,
            footnotes: beside("footnotes")?,
            endnotes: beside("endnotes")?,
            body,
        })
    }
}

/// How many bytes the file's XML unpacks to, as the file itself says without unpacking any: no
/// fewer than the characters it holds.
pub(super) fn unpacked(file: impl Read + std::io::Seek) -> Result<u64, String> {
    let mut file = ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut out = 0;
    for n in 0..file.len() {
        let entry = file.by_index_raw(n).map_err(|e| e.to_string())?;
        if entry
            .name()
            .is_ok_and(|name| name.to_ascii_lowercase().ends_with(".xml"))
        {
            out += entry.size();
        }
    }
    Ok(out)
}

/// What a part says of those it goes with: the kind of each, the last word of the address that
/// names it (the older addresses and the newer ones differ before it), and where it is.
struct Relations(Vec<(String, String)>);

impl Relations {
    /// Those the part at `path` lists, their places read from `folder`.
    fn of(file: &mut ZipArchive<Cursor<&[u8]>>, folder: &str, path: &str) -> Result<Self, String> {
        let Some(xml) = part(file, path)? else {
            return Ok(Self(Vec::new()));
        };
        let mut reader = Reader::from_reader(&xml[..]);
        let mut out = Vec::new();
        loop {
            match reader.read_event().map_err(|e| e.to_string())? {
                Event::Eof => return Ok(Self(out)),
                Event::Start(e) | Event::Empty(e)
                    if e.local_name().as_ref() == "Relationship"
                        && attribute(&e, "TargetMode").is_none_or(|mode| mode != "External") =>
                {
                    if let (Some(kind), Some(target)) =
                        (attribute(&e, "Type"), attribute(&e, "Target"))
                    {
                        let kind = kind.rsplit('/').next().unwrap_or_default().to_string();
                        out.push((kind, placed(folder, &target)));
                    }
                }
                _ => {}
            }
        }
    }

    fn target(&self, kind: &str) -> Option<String> {
        self.0
            .iter()
            .find(|(k, _)| k == kind)
            .map(|(_, target)| target.clone())
    }
}

/// A part's place in the file, given from `folder` or, after a `/`, from the top.
fn placed(folder: &str, target: &str) -> String {
    let from = if target.starts_with('/') { "" } else { folder };
    let mut out: Vec<&str> = Vec::new();
    for name in from.split('/').chain(target.split('/')) {
        match name {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            name => out.push(name),
        }
    }
    out.join("/")
}

/// One part unpacked; `None` when the file has none there.
fn part(file: &mut ZipArchive<Cursor<&[u8]>>, path: &str) -> Result<Option<Vec<u8>>, String> {
    let path = path.trim_start_matches('/');
    // The names of a file's parts are one when they are the same but for case.
    let Some(at) = (0..file.len()).find(
        |&n| matches!(file.name_for_index(n), Some(Ok(name)) if name.eq_ignore_ascii_case(path)),
    ) else {
        return Ok(None);
    };
    let entry = file.by_index(at).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    entry
        .take(MOST + 1)
        .read_to_end(&mut out)
        .map_err(|e| e.to_string())?;
    if out.len() as u64 > MOST {
        return Err(format!("{path} is too large"));
    }
    Ok(Some(out))
}
