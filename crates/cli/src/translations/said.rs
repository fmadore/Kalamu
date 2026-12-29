//! What `kalamu-cli translation` prints: each page with something to read again, its passages
//! beside their translations, how many pages were looked at; and what became of a passage said
//! to be right.

use kalamu_core::{Job, TranslationDoubtAbout};
use kalamu_engine::{LookedDoubt, LookedPage, TranslationReport};
use serde_json::json;

use crate::output::{Out, short};

/// How much of a passage a line shows a person; `--json` and the report hold it whole.
const SHOWN: usize = 160;

/// The pages with something to look at, or that could not be; with `all`, every page and what
/// was found right on it. Then how many pages there are.
pub(super) fn list(job: &Job, report: &TranslationReport, all: bool, out: Out) {
    for page in &report.pages {
        let shown = |d: &&LookedDoubt| all || (d.found_right_at.is_none() && !page.reviewed);
        let doubts: Vec<&LookedDoubt> = page.doubts.iter().filter(shown).collect();
        if !all && page.compared && doubts.is_empty() {
            continue;
        }
        let mut line = named(job, page);
        line.push_str(&match (page.compared, doubts.len()) {
            (false, _) => ": not compared, its original cannot be read or has changed".into(),
            (true, 0) => ": nothing to look at".into(),
            (true, _) if page.reviewed => " (reviewed)".into(),
            (true, _) => String::new(),
        });
        for doubt in &doubts {
            line.push_str(&passages(doubt));
        }
        out.say(
            line,
            json!({
                "event": "translation_page",
                "job": report.job_id,
                "setup": page.setup,
                "file": page.file,
                "piece": page.piece.label(),
                "compared": page.compared,
                "corrected": page.corrected,
                "reviewed": page.reviewed,
                "passages": doubts,
            }),
        );
    }
    let counts = &report.counts;
    let mut line = format!(
        "{} page(s) translated: {} with something to read against the original ({} passage(s))",
        counts.pages, counts.pages_to_look_at, counts.to_look_at
    );
    let said = [
        (counts.found_right, "passage(s) found right"),
        (counts.not_compared, "page(s) not compared"),
    ];
    for (count, what) in said.iter().filter(|(count, _)| *count > 0) {
        line.push_str(&format!(", {count} {what}"));
    }
    out.say(
        line,
        json!({ "event": "translation_checks", "job": report.job_id, "counts": counts }),
    );
    if counts.pages > counts.not_compared {
        out.note("What is not listed was not found to be right: read it as you would.");
    }
}

/// A passage said to be right, or to look at still, and on how many pages it is.
pub(super) fn checked(job: &Job, key: &str, pages: usize, right: bool, out: Out) {
    let said = if right { "found right" } else { "to look at" };
    let on = match pages {
        1 => String::new(),
        pages => format!(" on {pages} pages"),
    };
    out.say(
        format!("{}: {said}{on}", short(key)),
        json!({
            "event": "translation_checked",
            "job": job.id,
            "key": key,
            "pages": pages,
            "found_right": right,
        }),
    );
}

/// The page as other commands name it: `livre.txt 3 (flash)`, its set-up when there are several.
fn named(job: &Job, page: &LookedPage) -> String {
    let mut name = page.file.clone();
    let piece = page.piece.label();
    if !piece.is_empty() {
        name.push_str(&format!(" {piece}"));
    }
    if job.setups.len() > 1 {
        name.push_str(&format!(" ({})", page.setup));
    }
    name
}

/// What there is to look at, by its key, and the two passages under it.
fn passages(doubt: &LookedDoubt) -> String {
    let mut lines = format!("\n  {}  {}", short(&doubt.key), in_words(&doubt.about));
    if let Some(at) = doubt.found_right_at {
        lines.push_str(&format!(" (found right on {})", at.utc_date()));
    }
    // A whole page is not shown on a line.
    if matches!(doubt.about, TranslationDoubtAbout::Length { .. }) {
        return lines;
    }
    for (whose, words) in [
        ("original", &doubt.original),
        ("translation", &doubt.translation),
    ] {
        if !words.trim().is_empty() {
            lines.push_str(&format!(
                "\n      {:<12} {}",
                format!("{whose}:"),
                begun(words)
            ));
        }
    }
    lines
}

/// The words on one line, cut where they are long.
fn begun(words: &str) -> String {
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    match words.char_indices().nth(SHOWN) {
        Some((end, _)) => format!("{}…", words[..end].trim_end()),
        None => words,
    }
}

/// What a passage is to be looked at for, in plain English.
pub(crate) fn in_words(about: &TranslationDoubtAbout) -> String {
    match about {
        TranslationDoubtAbout::Paragraphs { count: 1 } => {
            "a paragraph that nothing seems to translate".into()
        }
        TranslationDoubtAbout::Paragraphs { count } => {
            format!("{count} paragraphs that nothing seems to translate")
        }
        TranslationDoubtAbout::Number { written, instead } if instead.is_empty() => {
            format!("“{written}” is not in the translation")
        }
        TranslationDoubtAbout::Number { written, instead } => {
            let instead: Vec<String> = instead.iter().map(|n| format!("“{n}”")).collect();
            format!(
                "“{written}” is not in the translation, which has {} there",
                instead.join(", ")
            )
        }
        TranslationDoubtAbout::Term {
            written,
            translation,
        } => format!(
            "the glossary has “{translation}” for “{written}”, which the translation does not use"
        ),
        TranslationDoubtAbout::Length { percent: 0 } => "the translation is empty".into(),
        TranslationDoubtAbout::Length { percent } => {
            format!("the page is {percent}% as long as usual here")
        }
    }
}
