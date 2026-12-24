//! What a project file may bring in. A file saved by Kalamu holds only this; one made by hand, or
//! changed since, may hold anything, so it is asked again here, for opening and checking alike:
//! the files it carries are of the kinds Kalamu reads, its frozen texts are named by their
//! content, its database runs nothing, and it points to no other computer than the one it was
//! opened from.

use std::path::{Path, PathBuf};

use kalamu_core::project_file as pf;
use kalamu_core::{InputKind, ProjectFileError};
use rusqlite::Connection;
use rusqlite::config::DbConfig;

use super::carried::Carried;

/// The fields of a stored source or job that name a file or a folder.
pub(super) const PATHS: [&str; 4] = ["path", "original_path", "origin_path", "folder"];

/// Reads the file with what SQLite advises for a database from elsewhere: nothing its schema
/// names is run or trusted. Kalamu's own has tables and indexes only.
pub(super) fn guard(file: &Connection) -> rusqlite::Result<()> {
    file.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    file.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    file.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)?;
    file.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_VIEW, false)?;
    file.pragma_update(None, "cell_size_check", true)
}

/// Whether a carried file's fingerprint is one: files are named by it here.
pub(super) fn is_fingerprint(sha256: &str) -> bool {
    sha256.len() == 64 && sha256.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The name of a frozen text here: its content's, whatever the file calls it, so it never takes
/// the place of another. A document unit's pages are a PDF.
pub(super) fn frozen_name(c: &Carried) -> String {
    let pdf = InputKind::from_path(Path::new(pf::last_part(&c.path))) == Some(InputKind::Pdf);
    let extension = if pdf { "pdf" } else { "txt" };
    format!("{}.{extension}", c.sha256.to_lowercase())
}

/// The name an original takes here before it is numbered: its own, cleaned of what this system
/// refuses, or its content's when nothing is left of it (a name Windows keeps for a device).
/// Refused when it is not of a kind Kalamu reads: no project holds one.
pub(super) fn original_name(c: &Carried) -> Result<String, ProjectFileError> {
    let named = [pf::last_part(&c.path), &c.file_name];
    let kind = |name: &str| InputKind::from_path(Path::new(name)).is_some();
    let cleaned = named
        .iter()
        .map(|name| pf::portable_name(name, ""))
        .find(|name| !name.is_empty());
    let name = cleaned.unwrap_or_else(|| {
        let extension = named
            .iter()
            .map(|name| name.trim_end_matches(['.', ' ']))
            .filter(|name| kind(name))
            .find_map(|name| Path::new(name).extension()?.to_str());
        format!("{}.{}", c.sha256, extension.unwrap_or_default())
    });
    if kind(&name) {
        Ok(name)
    } else {
        Err(ProjectFileError::Foreign(name))
    }
}

/// Paths on another computer, given a place in the project's own folder, where no file is: the
/// document shows as missing, its folders and its name still said, until the researcher points
/// to where its file is. Those on the computer the project file was opened from are kept.
#[derive(Debug)]
pub(super) struct Elsewhere {
    root: PathBuf,
    opened_from: Option<String>,
}

impl Elsewhere {
    /// `file` is the project file as the researcher chose it, `root` the project's folder.
    pub fn new(root: PathBuf, file: &Path) -> Self {
        Self {
            root,
            opened_from: server(&file.to_string_lossy()).filter(|s| !s.is_empty()),
        }
    }

    /// The place `path` takes here, or `None` when it is kept.
    pub fn moved(&self, path: &str) -> Option<String> {
        let server = server(path)?;
        if self.opened_from.as_ref() == Some(&server) {
            return None;
        }
        let parts = pf::path_parts(path);
        let place = parts
            .iter()
            .map(|part| pf::portable_name(part, "_"))
            .fold(self.root.clone(), |place, part| place.join(part));
        Some(place.display().to_string())
    }
}

/// The computer a path is on as Windows reads it (`\\server\share\…`, with either separator, and
/// its longer forms), in lowercase; empty for a device. `None` for this computer: a drive's
/// path, a Mac's or a Linux computer's.
fn server(path: &str) -> Option<String> {
    let path = path.replace('/', r"\");
    let long = [r"\\?\", r"\\.\", r"\??\"]
        .iter()
        .find_map(|prefix| path.strip_prefix(prefix));
    let on = match long {
        Some(rest) if is_drive(rest) => return None,
        Some(rest) => match rest.split_once('\\') {
            Some((unc, share)) if unc.eq_ignore_ascii_case("UNC") => share,
            _ => "",
        },
        None => path.strip_prefix(r"\\")?,
    };
    let server = on.split('\\').next().unwrap_or_default();
    Some(server.to_lowercase())
}

/// Whether a path starts with a drive's letter: `C:\…`.
fn is_drive(path: &str) -> bool {
    let mut chars = path.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic()) && chars.next() == Some(':')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_computer_a_path_is_on() {
        for (path, on) in [
            (r"C:\Users\Ama\lettre.pdf", None),
            (r"\\?\C:\Users\Ama\lettre.pdf", None),
            ("/Users/ama/lettre.pdf", None),
            ("https://www.youtube.com/watch?v=x", None),
            (r"\\NAS\archives\lettre.pdf", Some("nas")),
            ("//nas/archives/lettre.pdf", Some("nas")),
            (r"\/nas/archives\lettre.pdf", Some("nas")),
            (r"\\?\UNC\nas\archives\lettre.pdf", Some("nas")),
            (r"\\?\unc\nas\archives\lettre.pdf", Some("nas")),
            (r"\??\UNC\nas\archives\lettre.pdf", Some("nas")),
            (r"\\.\pipe\x", Some("")),
            (r"\\?\Volume{1}\x", Some("")),
            (r"\\", Some("")),
        ] {
            assert_eq!(server(path).as_deref(), on, "{path}");
        }
    }

    #[test]
    fn paths_on_the_computer_the_file_was_opened_from_are_kept() {
        let root = PathBuf::from("originals").join("p");
        let path = r"\\nas\archives\1915\lettre.pdf";
        let here = Elsewhere::new(root.clone(), Path::new(r"C:\Downloads\p.kalamu"));
        let moved = ["nas", "archives", "1915", "lettre.pdf"]
            .iter()
            .fold(root.clone(), |to, part| to.join(part));
        assert_eq!(here.moved(path), Some(moved.display().to_string()));
        assert_eq!(here.moved(r"C:\Archives\lettre.pdf"), None);

        let there = Elsewhere::new(root.clone(), Path::new(r"\\NAS\projects\p.kalamu"));
        assert_eq!(there.moved(path), None);
        assert!(there.moved(r"\\other\archives\lettre.pdf").is_some());
        assert!(there.moved(r"\\.\pipe\x").is_some());
    }
}
