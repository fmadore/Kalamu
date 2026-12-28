//! What the researcher's files say of themselves, read once while Kalamu is open and kept by
//! their content: how a TIFF's pages lie, which way the lines of a page run, and how long the text
//! of a word processor's file is. New job asks again at every change of a setting and every job
//! made, for each file of a document that may hold hundreds.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use kalamu_core::{PageFile, SourceFile};
use kalamu_media::{Lines, TextSource};

use crate::control::lock;

/// What is known of the files read so far, by the SHA-256 of each.
#[derive(Default)]
pub(crate) struct Facts {
    /// The quarter turns clockwise that put each page of a TIFF upright.
    turns: Mutex<HashMap<String, Arc<[u8]>>>,
    /// The bytes of the text of each file that is not its text alone, as it is read: a job made
    /// before Word files were read in full goes on reading less of them.
    texts: Mutex<HashMap<(String, String), u64>>,
    /// Which way the lines run on the pages looked at, each by its file and which of the file's
    /// pages it is, from 1: as the file shows it, before anything the researcher does to it.
    lines: Mutex<HashMap<(String, u32), Lines>>,
}

impl Facts {
    /// The turns `file` asks for, page by page ([`kalamu_media::turns_by_file`]): none for a file
    /// that is no TIFF, nor for one that cannot be read now, which is asked again.
    pub(crate) fn turns(&self, file: &PageFile) -> Arc<[u8]> {
        if let Some(known) = lock(&self.turns).get(&file.sha256) {
            return known.clone();
        }
        // Read without holding the lock: a file may be on a slow drive.
        let turns: Arc<[u8]> = kalamu_media::turns_by_file(file).unwrap_or_default().into();
        if !turns.is_empty() {
            lock(&self.turns).insert(file.sha256.clone(), turns.clone());
        }
        turns
    }

    /// How many bytes the text of a text source takes, for an estimate: its file's, or for a word
    /// processor's, compressed and holding its pictures too, those of the text read from it. One
    /// that cannot be read now counts as its file, and is asked again.
    pub(crate) fn text_bytes(&self, source: &SourceFile) -> u64 {
        let Ok(text) = TextSource::of_job(source) else {
            return source.size_bytes;
        };
        if let Some(told) = text.bytes_told(source.size_bytes) {
            return told;
        }
        let read_as = (source.sha256.clone(), format!("{:?}", source.read_as));
        if let Some(known) = lock(&self.texts).get(&read_as) {
            return *known;
        }
        let Ok(read) = text.text() else {
            return source.size_bytes;
        };
        let bytes = read.len() as u64;
        lock(&self.texts).insert(read_as, bytes);
        bytes
    }

    /// Which way the lines of a page run, once it was looked at.
    pub(crate) fn lines(&self, page: &(String, u32)) -> Option<Lines> {
        lock(&self.lines).get(page).copied()
    }

    /// Keeps what was seen of the pages looked at.
    pub(crate) fn keep_lines(&self, seen: impl IntoIterator<Item = ((String, u32), Lines)>) {
        lock(&self.lines).extend(seen);
    }
}
