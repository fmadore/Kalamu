//! The link a Mac's terminal finds the command line by, `/usr/local/bin/kalamu-cli`, read as
//! plain paths, so tested on every system; used by `macos.rs`.

// Read on a Mac only; the tests read it everywhere.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::path::{Component, Path, PathBuf};

/// Where the link is: `/usr/local/bin` is on the `PATH` of every shell on every Mac
/// (`/etc/paths`).
pub const LINK: &str = "/usr/local/bin/kalamu-cli";

/// Whether `program` is a `kalamu-cli` inside an app bundle (`….app/Contents/MacOS/kalamu-cli`):
/// a link is Kalamu's to change or remove only when it leads to one.
pub fn bundled(program: &Path) -> bool {
    let mut up = program.components().rev();
    let named = |c: Option<Component<'_>>, name: &str| {
        c.is_some_and(|c| c.as_os_str() == std::ffi::OsStr::new(name))
    };
    named(up.next(), "kalamu-cli")
        && named(up.next(), "MacOS")
        && named(up.next(), "Contents")
        && up.next().is_some_and(|c| {
            Path::new(c.as_os_str())
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("app"))
        })
}

/// Where a link's target leads, read relative to the link's folder when it is relative.
pub fn target(link: &Path, read: &Path) -> PathBuf {
    if read.is_absolute() {
        read.to_path_buf()
    } else {
        link.parent().unwrap_or(Path::new("/")).join(read)
    }
}

/// What the link at [`LINK`] is, from what is there.
#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    /// Nothing is there.
    Nothing,
    /// A link leading to this program.
    Here,
    /// A link of Kalamu's leading to another copy, or to one moved or deleted.
    Elsewhere,
    /// Something else: a file, a folder, a link to another program.
    Taken,
}

/// What a link leading to `led` (`None`: not a link) means for `program`.
pub fn found(led: Option<&Path>, program: &Path) -> Found {
    match led {
        None => Found::Taken,
        Some(led) if led == program => Found::Here,
        Some(led) if bundled(led) => Found::Elsewhere,
        Some(_) => Found::Taken,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_program_inside_an_app_bundle_is_kalamus() {
        assert!(bundled(Path::new(
            "/Applications/Kalamu.app/Contents/MacOS/kalamu-cli"
        )));
        assert!(bundled(Path::new(
            "/Users/ama/Apps/Kalamu 2.app/Contents/MacOS/kalamu-cli"
        )));
        assert!(!bundled(Path::new("/opt/homebrew/bin/kalamu-cli")));
        assert!(!bundled(Path::new(
            "/Applications/Kalamu.app/Contents/MacOS/ffmpeg"
        )));
        assert!(!bundled(Path::new(
            "/Users/ama/Kalamu/target/release/kalamu-cli"
        )));
    }

    #[test]
    fn a_link_is_read_as_what_it_leads_to() {
        let here = Path::new("/Applications/Kalamu.app/Contents/MacOS/kalamu-cli");
        assert_eq!(found(Some(here), here), Found::Here);
        assert_eq!(
            found(
                Some(Path::new(
                    "/Volumes/Old/Kalamu.app/Contents/MacOS/kalamu-cli"
                )),
                here
            ),
            Found::Elsewhere
        );
        assert_eq!(
            found(Some(Path::new("/opt/homebrew/bin/kalamu-cli")), here),
            Found::Taken
        );
        assert_eq!(found(None, here), Found::Taken);
        assert_eq!(
            target(Path::new(LINK), Path::new("../../../Applications/x")),
            Path::new("/usr/local/bin/../../../Applications/x")
        );
    }
}
