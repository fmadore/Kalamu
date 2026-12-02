//! An attachment's file name from the path a bibliography gives it. A file exported on Windows
//! names `C:\Users\…\file.pdf`, one exported on a Mac `/Users/…/file.pdf`, and either may be
//! read on the other system: the name is cut by hand at both separators, never through the
//! `Path` of the system running Kalamu.

/// The file name at the end of `path`, a path written on any system or a `file://` address
/// (its `%20` and the like decoded); `None` when it ends in a separator or names nothing.
pub fn file_name_of(path: &str) -> Option<String> {
    let path = path.trim();
    let lower = path.to_ascii_lowercase();
    let decoded;
    let path = if lower.starts_with("file:") {
        decoded = percent_decoded(&path["file:".len()..]);
        decoded.as_str()
    } else {
        path
    };
    if path.ends_with(['\\', '/']) {
        return None;
    }
    let name = kalamu_core::project_file::last_part(path).trim();
    (!name.is_empty() && name != "." && name != "..").then(|| name.to_string())
}

/// `%XX` sequences decoded as UTF-8; a sequence that is not one is kept as written.
fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let (Some(high), Some(low)) = (
                bytes.get(i + 1).and_then(|b| (*b as char).to_digit(16)),
                bytes.get(i + 2).and_then(|b| (*b as char).to_digit(16)),
            )
        {
            out.push((high * 16 + low) as u8);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_cut_from_windows_and_macos_paths_alike() {
        assert_eq!(
            file_name_of(r"C:\Users\me\Zotero\storage\AB12CD34\Traoré - 2019 - Islam.pdf")
                .as_deref(),
            Some("Traoré - 2019 - Islam.pdf")
        );
        assert_eq!(
            file_name_of("/Users/me/Zotero/storage/AB12CD34/Traoré - 2019 - Islam.pdf").as_deref(),
            Some("Traoré - 2019 - Islam.pdf")
        );
        assert_eq!(
            file_name_of("files/12/report.pdf").as_deref(),
            Some("report.pdf")
        );
        assert_eq!(
            file_name_of("file:///C:/Users/me/My%20Files/Caf%C3%A9.pdf").as_deref(),
            Some("Café.pdf")
        );
        assert_eq!(file_name_of(r"C:\Users\me\"), None);
        assert_eq!(file_name_of(""), None);
        // A `%` that is not a sequence is kept.
        assert_eq!(
            file_name_of("file:///tmp/100%.pdf").as_deref(),
            Some("100%.pdf")
        );
    }
}
