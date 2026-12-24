//! What Kalamu writes to its log goes into the diagnostics file. A path, a key or a quoted
//! passage is recognised there and cut down; a document's title or a model's words standing alone
//! are not, so no log line may be handed one: this reads every line the code logs.

use std::path::{Path, PathBuf};

/// What a value that would be a document's words, or a model's, ends with.
const NOT_LOGGED: [&str; 12] = [
    "answer",
    "content",
    "excerpt",
    "note",
    "passage",
    "prompt",
    "question",
    "quote",
    "stretch",
    "text",
    "title",
    "transcript",
];

/// The code of the app as it is released: no tests, nor what only a test build holds.
fn rust_files(folder: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if !matches!(name.as_str(), "tests" | "target" | "vendor") {
                rust_files(&path, out);
            }
        } else if name.ends_with(".rs")
            && !name.ends_with("tests.rs")
            && name != "test_overrides.rs"
        {
            out.push(path);
        }
    }
}

/// The arguments of each log line of `code`, with the line it starts at.
fn log_lines(code: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    for (at, _) in code.match_indices("tracing::") {
        let Some(open) = code[at..].find("!(").map(|i| at + i + 2) else {
            continue;
        };
        let level = &code[at + "tracing::".len()..open - 2];
        if !matches!(level, "error" | "warn" | "info" | "debug" | "trace") {
            continue;
        }
        let mut depth = 1;
        let end = code[open..]
            .find(|c| {
                depth += i32::from(c == '(') - i32::from(c == ')');
                depth == 0
            })
            .map_or(code.len(), |i| open + i);
        out.push((code[..at].lines().count(), &code[open..end]));
    }
    out
}

/// The name a logged value ends with: `title` for `document = %doc.title`, `count` for
/// `words = text.chars().count()`.
fn last_name(argument: &str) -> &str {
    let value = argument.rsplit_once('=').map_or(argument, |(_, v)| v);
    let value = value.trim().trim_end_matches([')', '(', '&', '?']);
    value
        .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or_default()
}

#[test]
fn no_log_line_is_handed_a_documents_title_or_anyones_words() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for folder in ["crates", "src-tauri/src", "helpers"] {
        rust_files(&root.join(folder), &mut files);
    }
    let mut lines = 0;
    let mut wrong = Vec::new();
    for file in &files {
        let code = std::fs::read_to_string(file).unwrap_or_default();
        for (line, arguments) in log_lines(&code) {
            lines += 1;
            for argument in arguments.split(',').filter(|a| !a.contains('"')) {
                if NOT_LOGGED.contains(&last_name(argument)) {
                    let name = file.strip_prefix(&root).unwrap_or(file).display();
                    wrong.push(format!("{name}:{line}: {}", argument.trim()));
                }
            }
        }
    }
    assert!(lines > 150, "only {lines} log lines read");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
