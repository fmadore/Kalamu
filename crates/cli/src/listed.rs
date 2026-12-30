//! A list of files given in a file (`--files-from`). What a command line holds is limited
//! (32,767 characters on Windows), and a choice of files made by a script, or listed by
//! `decide --list`, is often longer. One file, folder or YouTube link a line; after a tab, the
//! title its document takes in a project. The lists commands write of files are read back so.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use clap::Args;
use kalamu_core::SourceFile;
use kalamu_shell::exports::write_whole;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;

/// The list a command reads its files from too.
#[derive(Args, Default, Clone)]
pub struct FilesFrom {
    /// Also read the files listed in this text file, one a line, `-` for the standard input:
    /// for more files than a command line holds, such as those `decide --list` prints. A tab
    /// after a file, then a title, names its document in the project.
    #[arg(long, value_name = "LIST")]
    pub files_from: Option<PathBuf>,
}

/// The files a command was given, on its command line and in its list.
#[derive(Default, Clone)]
pub struct Given {
    pub files: Vec<PathBuf>,
    pub titles: Titles,
    /// The list's own name, without its extension: what a job of many files is named after, as
    /// one of a folder is named after the folder.
    pub list: Option<String>,
}

/// The titles a list gives files, each by its path as Kalamu keeps it, or its video's link.
#[derive(Default, Clone)]
pub struct Titles(HashMap<String, String>);

impl Titles {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// The title given to `source`'s file.
    pub fn of(&self, source: &SourceFile) -> Option<&str> {
        self.0.get(&source.path).map(String::as_str)
    }
}

impl FilesFrom {
    /// `named` on the command line, then the list's.
    pub fn with(&self, named: Vec<PathBuf>) -> Result<Given, CliError> {
        let mut given = Given {
            files: named,
            ..Given::default()
        };
        let Some(list) = &self.files_from else {
            return Ok(given);
        };
        given.list = (!is_input(list))
            .then(|| list.file_stem())
            .flatten()
            .map(|name| name.to_string_lossy().into_owned());
        let before = given.files.len();
        for (path, title) in lines(&read(list)?) {
            let path = PathBuf::from(path);
            if let Some(title) = title {
                given.titles.0.insert(titled(&path)?, title);
            }
            given.files.push(path);
        }
        if given.files.len() == before {
            return Err(CliError::Usage(format!(
                "{} lists no file: write one a line",
                name(list)
            )));
        }
        Ok(given)
    }
}

/// `-`: the standard input.
fn is_input(list: &Path) -> bool {
    list.as_os_str() == "-"
}

fn name(list: &Path) -> String {
    if is_input(list) {
        "the standard input".into()
    } else {
        list.display().to_string()
    }
}

/// The list's text, read as Kalamu reads a researcher's own: UTF-8, UTF-16 as Windows
/// PowerShell's `>` writes it, or Windows-1252.
fn read(list: &Path) -> Result<String, CliError> {
    let failed = |e: std::io::Error| CliError::Other(format!("{} cannot be read: {e}", name(list)));
    if is_input(list) {
        return crate::session::read_stdin_to_string()
            .map(|text| text.trim_start_matches('\u{feff}').to_string())
            .map_err(failed);
    }
    let bytes = std::fs::read(crate::session::resolve(list)).map_err(failed)?;
    Ok(kalamu_core::text_reading::read(&bytes))
}

/// Writes a list of files to `to`, one a line, in UTF-8: what a terminal's `>` writes of it loses
/// its accents on Windows.
pub fn write<'a>(
    to: &Path,
    files: impl Iterator<Item = &'a str>,
    out: Out,
) -> Result<Code, CliError> {
    let to = crate::session::resolve(to);
    let files: Vec<&str> = files.collect();
    let text: String = files.iter().map(|file| format!("{file}\n")).collect();
    write_whole(&to, text.as_bytes())
        .map_err(|e| CliError::Other(format!("{} could not be written: {e}", to.display())))?;
    out.say(
        format!("Wrote {} file(s) to {}", files.len(), to.display()),
        json!({ "event": "written", "path": to, "files": files.len() }),
    );
    Ok(Code::Done)
}

/// Each line's file and the title in its second column, blank lines passed over.
fn lines(text: &str) -> impl Iterator<Item = (String, Option<String>)> {
    text.lines().filter_map(|line| {
        let mut cells = line.split('\t').map(unquoted);
        let path = cells.next().filter(|path| !path.is_empty())?;
        Some((path, cells.next().filter(|title| !title.is_empty())))
    })
}

/// A cell without the quotation marks around it: Windows' *Copy as path* puts them around a
/// file, and a spreadsheet around a title that holds a comma or a mark, which it then doubles.
fn unquoted(cell: &str) -> String {
    let cell = cell.trim();
    match cell.strip_prefix('"').and_then(|c| c.strip_suffix('"')) {
        Some(inside) => inside.replace("\"\"", "\""),
        None => cell.to_string(),
    }
}

/// What a file's source is known by once it is read, for its title to find it.
fn titled(path: &Path) -> Result<String, CliError> {
    if let Some(video) = path.to_str().and_then(SourceFile::youtube) {
        return Ok(video.path);
    }
    let kept = crate::kept_path(path)?;
    if Path::new(&kept).is_dir() {
        return Err(CliError::Usage(format!(
            "{kept} is a folder: a title is given to a file"
        )));
    }
    Ok(kept)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_read_line_by_line_with_the_titles_it_gives() {
        let text = "one.txt\r\n\r\n  two words.txt  \n\"C:\\press\\three.txt\"\tThe third\n\
                    four.txt\t\nfive.txt\t\"Niger, the \"\"new\"\" imams\"\tMay\n\tno file\n";
        let read: Vec<_> = lines(text).collect();
        let line = |path: &str, title: Option<&str>| (path.to_string(), title.map(String::from));
        assert_eq!(
            read,
            [
                line("one.txt", None),
                line("two words.txt", None),
                line("C:\\press\\three.txt", Some("The third")),
                line("four.txt", None),
                // As a spreadsheet saves its columns; a third one is its own affair.
                line("five.txt", Some("Niger, the \"new\" imams")),
            ]
        );
    }

    /// As Windows PowerShell writes what a command prints: UTF-16, with its mark.
    #[test]
    fn a_list_saved_by_powershell_keeps_its_accents() {
        let folder = tempfile::tempdir().unwrap();
        let list = folder.path().join("list.txt");
        let mut bytes = vec![0xff, 0xfe];
        for unit in "Thèse/été.txt\r\n".encode_utf16() {
            bytes.extend(unit.to_le_bytes());
        }
        std::fs::write(&list, bytes).unwrap();
        let from = FilesFrom {
            files_from: Some(list),
        };
        let given = from.with(vec![PathBuf::from("first.txt")]).unwrap();
        assert_eq!(
            given.files,
            [PathBuf::from("first.txt"), PathBuf::from("Thèse/été.txt")]
        );
        assert!(given.titles.is_empty());
        assert_eq!(given.list.as_deref(), Some("list"));
    }

    #[test]
    fn an_empty_list_is_refused_and_so_is_a_title_for_a_folder() {
        let folder = tempfile::tempdir().unwrap();
        let list = folder.path().join("list.txt");
        let from = FilesFrom {
            files_from: Some(list.clone()),
        };
        std::fs::write(&list, "\n\n").unwrap();
        assert!(matches!(from.with(Vec::new()), Err(CliError::Usage(_))));
        std::fs::write(&list, format!("{}\tScans", folder.path().display())).unwrap();
        assert!(matches!(from.with(Vec::new()), Err(CliError::Usage(_))));
    }
}
