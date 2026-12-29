//! The parts of a Word file that hold its words, unpacked. They are found as Word finds them, by
//! what the file says of each: the main one is `word/document2.xml` in some.

use quick_xml::Reader;
use quick_xml::events::Event;

use crate::written::xml::attribute;
use crate::written::zipped::Zipped;

pub(super) struct Parts {
    /// The text itself.
    pub(super) body: Vec<u8>,
    pub(super) styles: Option<Vec<u8>>,
    pub(super) footnotes: Option<Vec<u8>>,
    pub(super) endnotes: Option<Vec<u8>>,
}

impl Parts {
    pub(super) fn of(bytes: &[u8]) -> Result<Self, String> {
        let mut file = Zipped::of(bytes)?;
        let main = Relations::of(&mut file, "", "_rels/.rels")?
            .target("officeDocument")
            .unwrap_or_else(|| "word/document.xml".to_string());
        let body = file.part(&main)?.ok_or("it holds no document")?;
        let (folder, name) = main.rsplit_once('/').unwrap_or(("", &main));
        let theirs = Relations::of(&mut file, folder, &format!("{folder}/_rels/{name}.rels"))?;
        let mut beside = |kind: &str| {
            let path = theirs
                .target(kind)
                .unwrap_or_else(|| format!("{folder}/{kind}.xml"));
            file.part(&path)
        };
        Ok(Self {
            styles: beside("styles")?,
            footnotes: beside("footnotes")?,
            endnotes: beside("endnotes")?,
            body,
        })
    }
}

/// What a part says of those it goes with: the kind of each, the last word of the address that
/// names it (the older addresses and the newer ones differ before it), and where it is.
struct Relations(Vec<(String, String)>);

impl Relations {
    /// Those the part at `path` lists, their places read from `folder`.
    fn of(file: &mut Zipped, folder: &str, path: &str) -> Result<Self, String> {
        let Some(xml) = file.part(path)? else {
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
