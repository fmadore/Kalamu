//! The names Kalamu gives files in one folder, each kept for one file (#238): a job's results,
//! one name per source, and the originals a project file carries, written when it is opened.
//!
//! A name already given is numbered, `scan (2)`, as Windows names copies, and the numbered name
//! is itself kept, so a file whose own name is `scan (2)` does not take it again: it becomes
//! `scan (2) (2)`. Windows and macOS ignore case, so names are compared without it. The names
//! follow the order they are asked for alone, never what is on disk.
//!
//! What a record gives as a name is one name here, never a path ([`is_one`]), and what stands in
//! the middle of one (a set-up's label) holds no character a system refuses ([`label`]). What
//! Windows or macOS refuses in a name, or keeps for itself, is said once, here ([`refused`],
//! [`is_device`]); what each caller writes in its place is its own.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use unicode_normalization::UnicodeNormalization;

/// Whether `name` is the name of one file on this system: not empty, no folder before it or
/// after it, neither `.` nor `..`, no drive.
pub fn is_one(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!((parts.next(), parts.next()), (Some(Component::Normal(part)), None) if part == name)
}

/// The place `path` names, to be set against another: the `..` it holds taken out, which a path
/// typed through the folder above keeps, and its separators alike, as paths are compared.
pub fn place_of(path: &str) -> PathBuf {
    let mut place = PathBuf::new();
    for part in Path::new(path).components() {
        let above = matches!(place.components().next_back(), Some(Component::Normal(_)));
        match part {
            Component::ParentDir if above => {
                place.pop();
            }
            part => place.push(part),
        }
    }
    place
}

/// The characters Windows or macOS refuses in a file's name, control characters aside. The
/// interface reads them from `src/lib/coreLists.json`.
pub const REFUSED: &str = "<>:\"/\\|?*";

/// Whether Windows or macOS refuses a character in a file's name.
pub fn refused(c: char) -> bool {
    c.is_control() || REFUSED.contains(c)
}

/// Whether Windows keeps a name for a device, whatever its case and what follows its first dot:
/// `CON`, `nul.txt`, `COM1`. A name with anything more before the dot (`CON 2`) is a file's.
pub fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default();
    let stem = stem.trim_end().to_uppercase();
    let port = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"));
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || port.is_some_and(|n| {
            let mut n = n.chars();
            // ¹, ² and ³ count as 1, 2 and 3 there.
            matches!(
                (n.next(), n.next()),
                (Some('0'..='9' | '¹' | '²' | '³'), None)
            )
        })
}

/// Whether a character stands in a set-up's label as it is.
fn in_a_label(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '-' | '_' | '.')
}

/// Whether `text` is a label a set-up can have had.
pub fn is_label(text: &str) -> bool {
    !text.is_empty() && text.chars().all(in_a_label)
}

/// A set-up's label as it stands in its files' names: safe on Windows and macOS, and short in
/// characters (Windows) and in UTF-8 bytes (macOS).
pub fn label(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if in_a_label(c) { c } else { '-' })
        .collect();
    let mut bytes = 0;
    cleaned
        .trim_matches(['-', '.'])
        .chars()
        .take(60)
        .take_while(|c| {
            bytes += c.len_utf8();
            bytes <= 90
        })
        .collect()
}

/// A name as it is set against the names of the files a folder holds: without case, which
/// Windows and macOS ignore, and its accents written one way, as macOS reads `é` and `e` with an
/// accent after it as one name. Letter by letter, so what one name begins with, folded, is what
/// the other begins with: a sigma is written by what follows it otherwise.
pub fn folded(name: &str) -> String {
    name.nfc()
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'ς' { 'σ' } else { c })
        .collect()
}

/// The names given so far in one folder, compared without case.
#[derive(Debug, Clone, Default)]
pub struct FolderNames {
    taken: HashSet<String>,
}

impl FolderNames {
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives `stem` followed by `extension` (written with its dot, or empty), or when that name
    /// is taken the first of `stem (2)`, `stem (3)`… that is free, and keeps it. Returns the name
    /// given, extension included.
    pub fn give(&mut self, stem: &str, extension: &str) -> String {
        self.give_where(stem, extension, |_| true)
    }

    /// [`FolderNames::give`], passing over the names `fits` refuses: one under which something
    /// else would meet what the folder holds.
    pub fn give_where(
        &mut self,
        stem: &str,
        extension: &str,
        mut fits: impl FnMut(&str) -> bool,
    ) -> String {
        let mut name = format!("{stem}{extension}");
        let mut n = 2u64;
        while !fits(&name) || !self.taken.insert(name.to_lowercase()) {
            name = format!("{stem} ({n}){extension}");
            n += 1;
        }
        name
    }

    /// Gives a file's name, numbered before its extension when taken: `draft_.pdf`, then
    /// `draft_ (2).pdf`. The extension is what follows the last dot, unless that dot starts the
    /// name.
    pub fn give_file(&mut self, name: &str) -> String {
        match name.rfind('.') {
            Some(dot) if dot > 0 => self.give(&name[..dot], &name[dot..]),
            _ => self.give(name, ""),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_one_name() {
        for name in ["lettre 1.pdf", "Église.d’Ouidah", ".notes", "a..b", "…"] {
            assert!(is_one(name), "{name}");
        }
        for name in ["", ".", "..", "/", "a/b", "a/", "/a", "./a", "../a", "a/.."] {
            assert!(!is_one(name), "{name}");
        }
    }

    #[test]
    fn what_a_system_refuses_or_keeps_is_known() {
        for c in "<>:\"/\\|?*\0\n\u{7f}\u{9f}".chars() {
            assert!(refused(c), "{c:?}");
        }
        for c in " .,;'’-_()[]&éñس中".chars() {
            assert!(!refused(c), "{c:?}");
        }
        for name in [
            "CON",
            "con",
            "Prn",
            "aux.pdf",
            "NUL.tar.gz",
            "nul .txt",
            "COM1",
            "lpt9.txt",
            "COM0",
            "COM²",
            "lpt¹.pdf",
        ] {
            assert!(is_device(name), "{name}");
        }
        for name in [
            "", ".", ".con", "CON 2", "console", "COM", "COM10", "LPT", "LPTé", "com-1", "lettre",
        ] {
            assert!(!is_device(name), "{name}");
        }
    }

    #[test]
    fn a_label_holds_no_separator() {
        for text in ["gemini-3.8-flash", "Église_2", "gemini-3.8-flash-2"] {
            assert!(is_label(text));
            assert_eq!(label(text), text);
        }
        for (text, clean) in [
            ("a/b", "a-b"),
            (r"..\..\x", "x"),
            ("../../x", "x"),
            ("qwen3:8b", "qwen3-8b"),
            ("/", ""),
        ] {
            assert!(!is_label(text), "{text}");
            assert_eq!(label(text), clean, "{text}");
        }
        assert!(label(&"é".repeat(200)).len() <= 90);
        assert_eq!(label(&"a".repeat(200)).len(), 60);
    }

    #[test]
    fn names_a_system_takes_for_one_are_folded_alike() {
        assert_eq!(folded("Église.PDF"), folded("e\u{301}glise.pdf"));
        // A capital sigma at a word's end, and the same word with more after it.
        assert!(folded("ΟΔΟΣ.v2").starts_with(&folded("ΟΔΟΣ")));
        assert_ne!(folded("lettre"), folded("lettre "));
    }

    #[test]
    fn a_numbered_name_is_kept_too() {
        let mut names = FolderNames::new();
        assert_eq!(names.give("scan", ""), "scan");
        assert_eq!(names.give("Scan", ""), "Scan (2)");
        // Its own name is the one just numbered: numbered again, never shared.
        assert_eq!(names.give("scan (2)", ""), "scan (2) (2)");
        assert_eq!(names.give("SCAN", ""), "SCAN (3)");
    }

    #[test]
    fn names_that_never_meet_are_numbered_as_before() {
        // Without a name that is another's number, the k-th of a name is `name (k)`.
        let mut names = FolderNames::new();
        let given: Vec<String> = ["Scan", "scan", "lettre", "SCAN"]
            .iter()
            .map(|s| names.give(s, ""))
            .collect();
        assert_eq!(given, ["Scan", "scan (2)", "lettre", "SCAN (3)"]);
    }

    #[test]
    fn a_name_that_does_not_fit_is_passed_over_and_stays_free() {
        let mut names = FolderNames::new();
        assert_eq!(names.give_where("scan", "", |n| n != "scan"), "scan (2)");
        assert_eq!(names.give("scan", ""), "scan");
        assert_eq!(names.give("scan", ""), "scan (3)");
    }

    #[test]
    fn a_file_is_numbered_before_its_extension() {
        let mut names = FolderNames::new();
        assert_eq!(names.give_file("draft_.pdf"), "draft_.pdf");
        assert_eq!(names.give_file("Draft_.PDF"), "Draft_ (2).PDF");
        assert_eq!(names.give_file("draft_ (2).pdf"), "draft_ (2) (2).pdf");
        assert_eq!(names.give_file("archive.tar.gz"), "archive.tar.gz");
        assert_eq!(names.give_file("archive.tar.gz"), "archive.tar (2).gz");
        assert_eq!(names.give_file(".notes"), ".notes");
        assert_eq!(names.give_file(".notes"), ".notes (2)");
        assert_eq!(names.give_file("README"), "README");
        assert_eq!(names.give_file("readme"), "readme (2)");
    }
}
