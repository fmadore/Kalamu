//! What a project file may bring in. A file saved by Kalamu holds only this; one made by hand, or
//! changed since, may hold anything, so it is asked again here, for opening and checking alike:
//! its database runs nothing, its frozen texts are named by their content, and the originals it
//! carries are written only when they are of a kind Kalamu reads.

use std::path::Path;

use kalamu_core::InputKind;
use kalamu_core::project_file as pf;
use rusqlite::Connection;
use rusqlite::config::DbConfig;

use super::carried::Carried;

/// Reads the file with what SQLite advises for a database from elsewhere: nothing its schema
/// names is run or trusted. Kalamu's own has tables and indexes only.
pub(super) fn guard(file: &Connection) -> rusqlite::Result<()> {
    file.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    file.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    file.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)?;
    file.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_VIEW, false)?;
    file.pragma_update(None, "cell_size_check", true)
}

/// The name of a frozen text here: its content's, whatever the file calls it, so it never takes
/// the place of another. A document unit's pages are a PDF.
pub(super) fn frozen_name(c: &Carried) -> String {
    let pdf = InputKind::from_path(Path::new(pf::last_part(&c.path))) == Some(InputKind::Pdf);
    let extension = if pdf { "pdf" } else { "txt" };
    format!("{}.{extension}", c.sha256.to_lowercase())
}

/// The name an original takes here before it is numbered: the first of its two names (its
/// path's, and the one it was added under) that says a kind Kalamu reads, cleaned of what either
/// system refuses, or its content's when nothing is left of it (a name Windows keeps for a
/// device). `None` when neither does: Kalamu could not read it, so it is not written, and shows
/// as an original not found.
pub(super) fn original_name(path: &str, file_name: &str, sha256: &str) -> Option<String> {
    let read = |name: &str| InputKind::from_path(Path::new(name)).is_some();
    [pf::last_part(path), file_name]
        .into_iter()
        .find_map(|name| {
            let cleaned = pf::portable_name(name, "");
            let own = if cleaned.is_empty() {
                let extension = Path::new(name.trim_end_matches(['.', ' '])).extension()?;
                format!("{sha256}.{}", extension.to_str()?)
            } else {
                cleaned
            };
            read(&own).then_some(own)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(path: &str, file_name: &str) -> Option<String> {
        original_name(path, file_name, &"ab".repeat(32))
    }

    #[test]
    fn an_original_keeps_the_name_that_says_what_it_is() {
        for (path, file_name, name) in [
            (
                r"C:\Archives\lettre 1.PDF",
                "autre.pdf",
                Some("lettre 1.PDF"),
            ),
            ("/Users/ama/lettre: 1?.pdf", "", Some("lettre_ 1_.pdf")),
            // Found again under a name that does not say what it is.
            (r"D:\copies\0001", "lettre 1.pdf", Some("lettre 1.pdf")),
            // Another kind, whichever name says it.
            (r"C:\Archives\lettre.pdf.exe", "lettre.hta", None),
            (r"C:\Archives\lettre.PDF.Js ", "", None),
            (r"C:\Archives\tableau.xlsx", "tableau.xlsx", None),
            ("", "", None),
            (r"C:\Archives\..", "../../lettre.lnk.", None),
        ] {
            assert_eq!(named(path, file_name).as_deref(), name, "{path}");
        }
        // Names Windows keeps for a device.
        let own = format!("{}.pdf", "ab".repeat(32));
        assert_eq!(named("/Users/ama/aux.pdf", "").as_ref(), Some(&own));
        assert_eq!(named("/Users/ama/aux", "con.pdf.").as_ref(), Some(&own));
        assert_eq!(named("/Users/ama/aux.exe", "nul"), None);
    }
}
