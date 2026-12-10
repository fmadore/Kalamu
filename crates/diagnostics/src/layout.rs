//! What the diagnostics file holds and how its zip is laid out:
//!
//! ```text
//! README.txt                 what each file is and what was taken out
//! about.json                 versions, the system, the engines installed, the graphics processor
//! settings.json              the settings, the folders chosen left out
//! logs/kalamu.log.<date>     the last seven daily logs, each cut down line by line
//! panic.log                  what the app wrote as it crashed, cut down the same way
//! panic.log.old              the earlier crashes, once panic.log grew past its limit
//! ```
//!
//! Every text in it goes through the [`Scrubber`]. The list the researcher sees before saving
//! and the zip written are made from the same [`Prepared`] files, so they cannot differ.

use std::io::{Seek, Write};

use serde::Serialize;
use ts_rs::TS;

use crate::scrub::Scrubber;

/// The daily logs the file holds, the newest.
pub const LOG_FILES: usize = 7;
/// The end of each daily log that the file holds, in bytes; a longer log loses its beginning.
pub const LOG_BYTES: u64 = 2 * 1024 * 1024;
/// The size past which `panic.log` is moved to `panic.log.old` before the next crash is
/// written, so that a crash repeated at every launch cannot fill the disk (#288).
pub const PANIC_LOG_LIMIT: u64 = 512 * 1024;
/// The most of one crash's record that is written to `panic.log`, in bytes.
pub const PANIC_RECORD_LIMIT: usize = 64 * 1024;
/// `panic.log` and the file it is moved to.
pub const PANIC_LOGS: [&str; 2] = ["panic.log", "panic.log.old"];
/// The daily logs' prefix, as the shell names them (`kalamu.log.2026-11-28`).
pub const LOG_PREFIX: &str = "kalamu.log.";

/// What one file in the zip is, for the list the interface shows in its own words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DiagnosticsPart {
    /// What the file is, in English, for whoever reads it.
    Readme,
    /// Versions, the system, the engines installed, the graphics processor found.
    About,
    /// The settings, without the folders chosen.
    Settings,
    /// A day's log.
    Log,
    /// What the app wrote as it crashed.
    Panic,
}

/// One file in the zip, as the interface lists it before saving.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct DiagnosticsEntry {
    /// Its name in the zip (`logs/kalamu.log.2026-11-28`).
    pub name: String,
    pub part: DiagnosticsPart,
    #[ts(type = "number")]
    pub bytes: u64,
}

/// A file's name and its text, as the shell read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedText {
    pub name: String,
    pub text: String,
}

/// What the shell gathered, not yet cut down.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    /// Versions, the system, the engines installed, the graphics processor, the servers'
    /// count: whatever the shell found, as JSON.
    pub about: serde_json::Value,
    /// The settings as they are saved.
    pub settings: serde_json::Value,
    /// The daily logs chosen by [`recent_logs`], each named as on disk.
    pub logs: Vec<NamedText>,
    /// `panic.log` and `panic.log.old`, those that exist.
    pub panics: Vec<NamedText>,
    /// Words to take out wherever they are: the user name, the names and addresses of the
    /// researcher's own servers.
    pub private: Vec<String>,
    /// What the researcher's servers said as the file was made: their version and the models
    /// they hold in memory (#375), written into `about.json`.
    pub servers: Vec<crate::ServerRunning>,
}

/// The files of the zip, cut down and ready to write.
#[derive(Debug, Clone)]
pub struct Prepared {
    files: Vec<(DiagnosticsEntry, Vec<u8>)>,
}

#[derive(Debug, thiserror::Error)]
pub enum DiagnosticsError {
    #[error("the diagnostics file could not be written: {0}")]
    Write(#[from] std::io::Error),
    #[error("the diagnostics file could not be written: {0}")]
    Zip(#[from] zip::result::ZipError),
}

/// Settings keys whose value is a folder of the researcher's: replaced by whether one is set.
const FOLDER_KEYS: &[&str] = &["last_folder", "path"];
const FOLDER_SET: &str = "(a folder chosen)";

const README: &str = "\
Kalamu diagnostics file

Saved by Kalamu's Settings > About > Save a diagnostics file. Kalamu did not send it: attach
it to a report on GitHub (https://github.com/fmadore/Kalamu/issues) if you choose to.

about.json      Kalamu's version and build, the system and its version, the webview, the
                versions of FFmpeg, llama.cpp and Tesseract, the offline models installed,
                where each runs, the graphics processor found, how many servers of your
                own are set up (not their names or addresses), and for each that says,
                its program's version and the models it holds in memory with their sizes.
settings.json   Your settings, with the folders you chose left out.
logs/           The last seven daily logs.
panic.log       What Kalamu wrote when it crashed, if it ever did.

Before anything was written here, every line was cut down: a path keeps its last two parts
and the user folder is named (user); a web address keeps its host and path, and a server on
your computer or network, or one of your own, becomes (a server's address); keys and tokens
become (a key); a field that could hold text and any long quoted passage become (text left
out); the user name and your servers' names become (private).

The file holds no document, no text read from one, no prompt or answer, and no key.
";

impl Prepared {
    /// The files in the zip, in order, with their sizes once cut down.
    pub fn entries(&self) -> Vec<DiagnosticsEntry> {
        self.files.iter().map(|(entry, _)| entry.clone()).collect()
    }

    /// Writes the zip to `writer`.
    pub fn write<W: Write + Seek>(&self, writer: W) -> Result<(), DiagnosticsError> {
        let mut zip = zip::ZipWriter::new(writer);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (entry, bytes) in &self.files {
            zip.start_file(entry.name.as_str(), options)?;
            zip.write_all(bytes)?;
        }
        zip.finish()?;
        Ok(())
    }
}

/// The files of the zip, every text cut down.
pub fn prepare(inputs: &Inputs) -> Prepared {
    let scrubber = Scrubber::new(inputs.private.iter().cloned());
    let mut files = Vec::new();
    let mut add = |name: String, part: DiagnosticsPart, bytes: Vec<u8>| {
        let entry = DiagnosticsEntry {
            name,
            part,
            bytes: bytes.len() as u64,
        };
        files.push((entry, bytes));
    };

    add("README.txt".into(), DiagnosticsPart::Readme, README.into());
    add(
        "about.json".into(),
        DiagnosticsPart::About,
        pretty(&scrubber.json(crate::servers::with_servers(
            inputs.about.clone(),
            &inputs.servers,
        ))),
    );
    add(
        "settings.json".into(),
        DiagnosticsPart::Settings,
        pretty(&scrubber.json(without_folders(inputs.settings.clone()))),
    );
    for log in &inputs.logs {
        // Only a daily log's own name, so nothing the shell read can name a place in the zip.
        if is_daily_log(&log.name) {
            add(
                format!("logs/{}", log.name),
                DiagnosticsPart::Log,
                scrubber.text(&log.text).into_bytes(),
            );
        }
    }
    for panic in &inputs.panics {
        if PANIC_LOGS.contains(&panic.name.as_str()) {
            add(
                panic.name.clone(),
                DiagnosticsPart::Panic,
                scrubber.text(&panic.text).into_bytes(),
            );
        }
    }
    Prepared { files }
}

fn pretty(value: &serde_json::Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

/// The settings with every folder chosen replaced by whether one is.
fn without_folders(value: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(key, value)| {
                    let value = if FOLDER_KEYS.contains(&key.as_str()) && !value.is_null() {
                        Value::String(FOLDER_SET.into())
                    } else {
                        without_folders(value)
                    };
                    (key, value)
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(without_folders).collect()),
        other => other,
    }
}

/// Whether `name` is a daily log's: `kalamu.log.` and a date.
fn is_daily_log(name: &str) -> bool {
    name.strip_prefix(LOG_PREFIX).is_some_and(|date| {
        date.len() == 10
            && date.char_indices().all(|(i, c)| {
                if i == 4 || i == 7 {
                    c == '-'
                } else {
                    c.is_ascii_digit()
                }
            })
    })
}

/// The daily logs the file holds, from the names in the logs folder: the [`LOG_FILES`] newest,
/// newest first. Other files are left.
pub fn recent_logs<S: AsRef<str>>(names: &[S]) -> Vec<String> {
    let mut logs: Vec<String> = names
        .iter()
        .map(|name| name.as_ref())
        .filter(|name| is_daily_log(name))
        .map(str::to_owned)
        .collect();
    logs.sort_unstable_by(|a, b| b.cmp(a));
    logs.truncate(LOG_FILES);
    logs
}

/// The text of a log's end as read from disk: `cut` when its beginning was left, in which case
/// the first line, read from its middle, is dropped too. Bytes that are not UTF-8 are replaced.
pub fn text_from_tail(bytes: &[u8], cut: bool) -> String {
    let text = String::from_utf8_lossy(bytes);
    if cut {
        match text.split_once('\n') {
            Some((_, rest)) => rest.to_owned(),
            None => String::new(),
        }
    } else {
        text.into_owned()
    }
}

/// The first `max` bytes of `text`, cut where a character starts: one crash's record as
/// `panic.log` keeps it.
pub fn cut_to_bytes(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Whether `panic.log` has grown past [`PANIC_LOG_LIMIT`] and is to be moved aside first.
pub fn panic_log_full(bytes: u64) -> bool {
    bytes > PANIC_LOG_LIMIT
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
