//! The `--json` contract's names: every `"event"` the command line can print is listed in
//! `events.txt` beside this file, one a line, sorted. A script reads these names, so one added
//! or renamed shows up in review as a changed line of that list, never by accident.
//!
//! Two checks hold the list to the code. The source is read for every `"event": "name"` written
//! out, and each must be listed; and every listed name must still be written somewhere in the
//! source, so a name no longer printed leaves the list. A name handed in as a value (`"event":
//! event`) is not seen by the first check: [`Out::say`](crate::output::Out::say) refuses, in
//! the tests, any event the list does not hold, so one a test prints is caught there.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::output::known_events;

/// The command line's own source files, the tests left out.
fn sources() -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, found: &mut Vec<(PathBuf, String)>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name();
            if path.is_dir() {
                if name != "tests" {
                    walk(&path, found);
                }
            } else if path.extension().is_some_and(|e| e == "rs") && name != "tests.rs" {
                let text = std::fs::read_to_string(&path).unwrap();
                found.push((path, text));
            }
        }
    }
    let mut found = Vec::new();
    walk(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    assert!(found.len() > 30, "the command line's source was not found");
    found
}

/// Every name written out after `"event":` in `text`; a value handed in is skipped.
fn written(text: &str) -> Vec<&str> {
    const KEY: &str = "\"event\":";
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(KEY) {
        rest = rest[at + KEY.len()..].trim_start();
        if let Some(name) = rest.strip_prefix('"').and_then(|r| r.split('"').next()) {
            names.push(name);
        }
    }
    names
}

#[test]
fn the_list_is_sorted_and_names_each_event_once() {
    let listed: Vec<&str> = include_str!("events.txt").lines().collect();
    let mut sorted = listed.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(
        listed, sorted,
        "events.txt: one name a line, sorted, none twice"
    );
}

#[test]
fn every_event_written_in_the_source_is_listed() {
    let known = known_events();
    let mut unlisted = BTreeSet::new();
    for (path, text) in sources() {
        for name in written(&text) {
            if !known.contains(name) {
                unlisted.insert(format!("{name} ({})", path.display()));
            }
        }
    }
    assert!(
        unlisted.is_empty(),
        "new or renamed --json events: add them to crates/cli/src/tests/events.txt, and say so \
         in the pull request, since scripts read these names:\n{}",
        unlisted.into_iter().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn every_listed_event_is_still_written_somewhere() {
    let sources = sources();
    let gone: Vec<&str> = known_events()
        .into_iter()
        .filter(|name| {
            let quoted = format!("\"{name}\"");
            !sources.iter().any(|(_, text)| text.contains(&quoted))
        })
        .collect();
    assert!(
        gone.is_empty(),
        "events no longer printed: take them out of crates/cli/src/tests/events.txt, and say so \
         in the pull request, since scripts read these names: {gone:?}"
    );
}

/// The guide promises its readers every event, by command.
#[test]
fn every_listed_event_is_in_the_guide() {
    let guide = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/guide");
    for page in ["command-line-scripts.md", "fr/command-line-scripts.md"] {
        let text = std::fs::read_to_string(guide.join(page)).unwrap();
        let missing: BTreeSet<&str> = known_events()
            .into_iter()
            .filter(|name| !text.contains(&format!("`{name}`")))
            .collect();
        assert!(
            missing.is_empty(),
            "add these events to the table “by command” of docs/guide/{page}: {missing:?}"
        );
    }
}

#[test]
fn a_name_is_read_whether_it_follows_on_the_line_or_the_next() {
    assert_eq!(
        written(
            "json!({ \"event\": \"made\" }) json!({\n \"event\":\n \"gone\", \"event\": event })"
        ),
        ["made", "gone"]
    );
}
