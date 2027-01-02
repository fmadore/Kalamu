//! Files and folders dropped or chosen for a task, or for a project, expanded to the files it
//! reads: folders
//! walked (eight deep at most), each folder's entries in order so numbered scans keep theirs,
//! and macOS's metadata files left out. What gave the task nothing is named, so New job can say
//! so rather than drop it unseen; a subtitle file, which no task reads, is named apart, for its
//! import to be offered. Only listings are read, never a file's content.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use kalamu_core::{InputKind, Task};
use serde::Serialize;
use ts_rs::TS;

/// How deep a folder dropped is walked.
const DEEPEST: usize = 8;

/// What dropping or choosing files gave a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Expanded {
    /// The files the task reads, in order.
    pub paths: Vec<String>,
    /// The files and folders dropped or chosen that gave none: a file of another kind, or a
    /// folder with nothing the task reads inside. Files of another kind inside a folder are not
    /// listed: a folder of scans often holds a stray file or two.
    pub refused: Vec<Refused>,
    /// The subtitle files among them and inside the folders, in order: transcripts to import,
    /// whatever the task.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub captions: Vec<String>,
    /// PAGE XML or ALTO XML files among them and inside the folders, in order: placed
    /// extractions to import, whatever the task.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub ocr_xml: Vec<String>,
}

/// A file or folder that gave the task nothing to read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Refused {
    pub path: String,
    pub file_name: String,
    /// The kind of a file Kalamu reads in another task; `None` for a folder or a file of a
    /// kind Kalamu does not read at all.
    pub kind: Option<InputKind>,
    pub folder: bool,
}

/// The files met while walking.
#[derive(Default)]
struct Met {
    read: Vec<PathBuf>,
    captions: Vec<PathBuf>,
    ocr_xml: Vec<PathBuf>,
}

impl Met {
    fn count(&self) -> usize {
        self.read.len() + self.captions.len() + self.ocr_xml.len()
    }
}

/// `paths` expanded to the files `task` reads, or to every file Kalamu reads for a project's
/// documents, with those that gave none.
pub fn expand(paths: Vec<String>, task: Option<Task>) -> Expanded {
    let mut met = Met::default();
    let mut refused = Vec::new();
    for p in paths {
        let path = Path::new(&p);
        let before = met.count();
        walk(path, task, &mut met, 0);
        if met.count() == before && !is_apple_double(path) {
            let folder = path.is_dir();
            refused.push(Refused {
                file_name: path
                    .file_name()
                    .map_or_else(|| p.clone(), |n| n.to_string_lossy().into_owned()),
                kind: if folder {
                    None
                } else {
                    InputKind::from_path(path)
                },
                folder,
                path: p,
            });
        }
    }
    // A folder dropped with a file inside it names that file twice: once each, in order.
    let once = |found: Vec<PathBuf>| {
        let mut seen = HashSet::new();
        let paths = found.into_iter().map(|p| p.display().to_string());
        paths.filter(|p| seen.insert(p.clone())).collect()
    };
    Expanded {
        paths: once(met.read),
        refused,
        captions: once(met.captions),
        ocr_xml: once(met.ocr_xml),
    }
}

fn walk(path: &Path, task: Option<Task>, met: &mut Met, depth: usize) {
    if is_apple_double(path) {
        return;
    }
    if path.is_dir() {
        if depth > DEEPEST {
            return;
        }
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        let mut children: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        children.sort();
        for child in children {
            walk(&child, task, met, depth + 1);
        }
    } else if let Some(kind) = InputKind::from_path(path) {
        if kind == InputKind::Captions {
            met.captions.push(path.to_path_buf());
        } else if kind == InputKind::OcrXml {
            met.ocr_xml.push(path.to_path_buf());
        } else if task.is_none_or(|t| t.reads_source(kind)) {
            met.read.push(path.to_path_buf());
        }
    }
}

/// The `._name.pdf` beside `name.pdf` that macOS writes on USB drives and network shares to
/// hold the file's metadata: it has the extension of the file but none of its content, and
/// the folder reaches Windows PCs too.
pub fn is_apple_double(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with("._"))
}

/// Whether a file or a folder of this name is a program's and not the researcher's: hidden, as
/// half-written files and [macOS's own](is_apple_double) are, or Word's beside a document open
/// in it. Named by hand it is read all the same; a folder gone through by itself leaves it.
pub fn is_a_programs(name: &str) -> bool {
    name.starts_with('.') || name.starts_with("~$")
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_expands_without_the_metadata_files_macos_leaves() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("page-01.jpg"), b"jpeg").unwrap();
        std::fs::write(dir.path().join("._page-01.jpg"), b"metadata").unwrap();
        let found = expand(
            vec![dir.path().display().to_string()],
            Some(Task::TextExtraction),
        )
        .paths;
        assert_eq!(found.len(), 1);
        assert!(found[0].ends_with("page-01.jpg") && !found[0].contains("._"));
    }

    #[test]
    fn files_the_task_cannot_read_are_named_with_their_kind() {
        let dir = tempfile::tempdir().unwrap();
        let scan = dir.path().join("page-01.jpg");
        let interview = dir.path().join("interview.mp3");
        let archive = dir.path().join("letters.zip");
        let empty = dir.path().join("empty");
        for f in [&scan, &interview, &archive] {
            std::fs::write(f, b"bytes").unwrap();
        }
        std::fs::create_dir(&empty).unwrap();
        let all = [&scan, &interview, &archive, &empty].map(|p| p.display().to_string());
        let found = expand(all.to_vec(), Some(Task::TextExtraction));
        assert_eq!(found.paths, vec![all[0].clone()]);
        let refused: Vec<_> = found
            .refused
            .iter()
            .map(|r| (r.file_name.as_str(), r.kind, r.folder))
            .collect();
        assert_eq!(
            refused,
            vec![
                ("interview.mp3", Some(InputKind::Audio), false),
                ("letters.zip", None, false),
                ("empty", None, true),
            ]
        );
    }

    #[test]
    fn a_project_takes_every_file_kalamu_reads() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.jpg", "b.mp3", "c.odt", "d.zip"] {
            std::fs::write(dir.path().join(name), b"bytes").unwrap();
        }
        let folder = dir.path().display().to_string();
        let archive = dir.path().join("d.zip").display().to_string();
        let found = expand(vec![folder, archive.clone()], None);
        let ends = |p: &String| p.rsplit('.').next().unwrap().to_string();
        let kinds: Vec<_> = found.paths.iter().map(ends).collect();
        assert_eq!(kinds, ["jpg", "mp3", "odt"]);
        assert_eq!(found.refused.len(), 1);
        assert_eq!(found.refused[0].path, archive);
    }

    /// Whatever was asked for, a subtitle file is offered to be imported: beside a recording,
    /// alone in its folder, dropped twice.
    #[test]
    fn subtitle_files_are_named_apart() {
        let dir = tempfile::tempdir().unwrap();
        let alone = dir.path().join("captions");
        std::fs::create_dir(&alone).unwrap();
        for path in [
            dir.path().join("interview.mp3"),
            dir.path().join("interview.srt"),
            alone.join("talk.VTT"),
        ] {
            std::fs::write(path, b"bytes").unwrap();
        }
        let folder = |path: &Path| path.display().to_string();
        let interview = folder(&dir.path().join("interview.srt"));
        let talk = folder(&alone.join("talk.VTT"));
        for task in [
            None,
            Some(Task::AudioTranscription),
            Some(Task::TextExtraction),
        ] {
            let found = expand(vec![folder(dir.path()), interview.clone()], task);
            assert_eq!(
                found.captions,
                [talk.clone(), interview.clone()],
                "{task:?}"
            );
            assert_eq!(
                found.paths.len(),
                usize::from(task != Some(Task::TextExtraction))
            );
            assert!(found.refused.is_empty(), "{:?}", found.refused);
        }
        // Another file with nothing to read is refused beside them.
        let found = expand(
            vec![folder(&alone), folder(&dir.path().join("a.zip"))],
            None,
        );
        assert_eq!((found.captions.len(), found.refused.len()), (1, 1));
    }

    #[test]
    fn numbered_scans_keep_their_order_and_a_file_named_twice_is_listed_once() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["page-02.jpg", "page-10.jpg", "page-01.jpg"] {
            std::fs::write(dir.path().join(name), b"jpeg").unwrap();
        }
        let folder = dir.path().display().to_string();
        let inside = dir.path().join("page-02.jpg").display().to_string();
        let found = expand(vec![folder, inside], Some(Task::TextExtraction));
        let names: Vec<_> = found
            .paths
            .iter()
            .map(|p| {
                Path::new(p)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(names, ["page-01.jpg", "page-02.jpg", "page-10.jpg"]);
        assert!(found.refused.is_empty());
    }

    #[test]
    fn a_folder_past_eight_levels_is_not_walked() {
        let dir = tempfile::tempdir().unwrap();
        let mut deep = dir.path().to_path_buf();
        for level in 0..=DEEPEST {
            deep.push(format!("level-{level}"));
        }
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::write(deep.join("page.jpg"), b"jpeg").unwrap();
        let shallower = deep.parent().unwrap().join("page.jpg");
        std::fs::write(&shallower, b"jpeg").unwrap();
        let found = expand(
            vec![dir.path().display().to_string()],
            Some(Task::TextExtraction),
        );
        assert_eq!(found.paths, vec![shallower.display().to_string()]);
    }

    #[test]
    fn a_metadata_file_dropped_alone_is_neither_read_nor_named() {
        let dir = tempfile::tempdir().unwrap();
        let metadata = dir.path().join("._page-01.jpg");
        std::fs::write(&metadata, b"metadata").unwrap();
        assert!(is_apple_double(&metadata));
        assert!(!is_apple_double(&dir.path().join("page-01.jpg")));
        let found = expand(
            vec![metadata.display().to_string()],
            Some(Task::TextExtraction),
        );
        assert!(found.paths.is_empty() && found.refused.is_empty());
    }
}
