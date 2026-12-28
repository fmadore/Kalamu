//! The parts a word processor's file is made of: a zip file, whichever program saved it. Nothing
//! is unpacked on the disk.

use std::io::{Cursor, Read, Seek};

use zip::ZipArchive;

/// The most one part of the file may unpack to: a long book's text is a few megabytes.
const MOST: u64 = 64 * 1024 * 1024;

pub(crate) struct Zipped<'a>(ZipArchive<Cursor<&'a [u8]>>);

impl<'a> Zipped<'a> {
    pub(crate) fn of(bytes: &'a [u8]) -> Result<Self, String> {
        ZipArchive::new(Cursor::new(bytes))
            .map(Self)
            .map_err(|e| e.to_string())
    }

    /// One part unpacked; `None` when the file has none there.
    pub(crate) fn part(&mut self, path: &str) -> Result<Option<Vec<u8>>, String> {
        let path = path.trim_start_matches('/');
        // The names of a file's parts are one when they are the same but for case.
        let place = (0..self.0.len()).find(|&n| {
            matches!(self.0.name_for_index(n), Some(Ok(name)) if name.eq_ignore_ascii_case(path))
        });
        let Some(at) = place else {
            return Ok(None);
        };
        let entry = self.0.by_index(at).map_err(|e| e.to_string())?;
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
}

/// How many bytes the file's XML unpacks to, as the file itself says without unpacking any.
pub(crate) fn unpacked(file: impl Read + Seek) -> Result<u64, String> {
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
