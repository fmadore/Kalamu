//! A `PATH` value read as Windows writes it, entries separated by `;`, and the command line's
//! folder added to it or taken out of it, every other entry left exactly as it was. Plain text,
//! so tested on every system; used by `windows.rs`.

// Read on Windows only; the tests read it everywhere.
#![cfg_attr(not(windows), allow(dead_code))]

use std::path::Path;

/// Whether two entries name the same folder: Windows compares paths without regard to case, and
/// a final backslash, surrounding quotes or spaces change nothing.
fn same(entry: &str, folder: &str) -> bool {
    fn plain(s: &str) -> String {
        s.trim()
            .trim_matches('"')
            .trim_end_matches(['\\', '/'])
            .to_lowercase()
    }
    let entry = plain(entry);
    !entry.is_empty() && entry == plain(folder)
}

/// Whether `value` holds `folder` among its entries.
pub fn holds(value: &str, folder: &Path) -> bool {
    let folder = folder.to_string_lossy();
    value.split(';').any(|entry| same(entry, &folder))
}

/// `value` with `folder` added at its end, after everything the researcher already has, so it
/// shadows nothing; `None` when it is there already.
pub fn with(value: &str, folder: &Path) -> Option<String> {
    if holds(value, folder) {
        return None;
    }
    let folder = folder.to_string_lossy();
    Some(if value.is_empty() || value.ends_with(';') {
        format!("{value}{folder}")
    } else {
        format!("{value};{folder}")
    })
}

/// `value` with every entry naming `folder` taken out and the others kept as they were, in
/// their order; `None` when it holds none.
pub fn without(value: &str, folder: &Path) -> Option<String> {
    if !holds(value, folder) {
        return None;
    }
    let folder = folder.to_string_lossy();
    let kept: Vec<&str> = value
        .split(';')
        .filter(|entry| !same(entry, &folder))
        .collect();
    Some(kept.join(";"))
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn cli() -> PathBuf {
        PathBuf::from(r"C:\Users\Ama\AppData\Local\Kalamu\cli")
    }

    #[test]
    fn the_folder_goes_last_and_once() {
        let value = r"%USERPROFILE%\AppData\Local\Microsoft\WindowsApps;C:\tools";
        let added = with(value, &cli()).expect("added");
        assert_eq!(
            added,
            format!(r"{value};C:\Users\Ama\AppData\Local\Kalamu\cli")
        );
        assert_eq!(with(&added, &cli()), None);
        // A value that ends with the separator gets no second one, and an empty one the folder
        // alone.
        assert_eq!(
            with(r"C:\tools;", &cli()).as_deref(),
            Some(r"C:\tools;C:\Users\Ama\AppData\Local\Kalamu\cli")
        );
        assert_eq!(
            with("", &cli()).as_deref(),
            Some(r"C:\Users\Ama\AppData\Local\Kalamu\cli")
        );
    }

    #[test]
    fn the_same_folder_is_known_however_it_is_written() {
        for written in [
            r"c:\users\ama\appdata\local\kalamu\cli",
            r"C:\Users\Ama\AppData\Local\Kalamu\cli\",
            r#""C:\Users\Ama\AppData\Local\Kalamu\cli""#,
            r"  C:\Users\Ama\AppData\Local\Kalamu\cli ",
        ] {
            assert!(holds(&format!(r"C:\tools;{written}"), &cli()), "{written}");
        }
        assert!(!holds(r"C:\Users\Ama\AppData\Local\Kalamu", &cli()));
        assert!(!holds(r"C:\Users\Ama\AppData\Local\Kalamu\cli2", &cli()));
    }

    #[test]
    fn taking_it_out_leaves_every_other_entry_as_it_was() {
        let value = r"%USERPROFILE%\bin;;C:\Users\Ama\AppData\Local\Kalamu\cli\;C:\tools;c:\users\ama\appdata\local\kalamu\cli";
        assert_eq!(
            without(value, &cli()).as_deref(),
            Some(r"%USERPROFILE%\bin;;C:\tools")
        );
        assert_eq!(without(r"%USERPROFILE%\bin;C:\tools", &cli()), None);
        assert_eq!(
            without(r"C:\Users\Ama\AppData\Local\Kalamu\cli", &cli()).as_deref(),
            Some("")
        );
    }
}
