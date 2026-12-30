//! Lines sent to a model each after its number, `[12] what it says`, and read back by those
//! numbers: a transcript translated line by line ([`crate::aligned`]), and a page's lines
//! corrected where they stand on it (the engine's `placed`). The model answers in one field of
//! entries, a number and its line each ([`schema`]), taken only when it gives back every number
//! sent, once, and no other ([`read`]): the engine otherwise asks again, as for any broken
//! answer, rather than have one line's words put in another's place.

use std::ops::Range;

use crate::analysis::answer_text;
use crate::{AnalysisSchema, Field, FieldAnswer, FieldKind, one_line};

/// The field that holds the lines given back.
pub const LINES: &str = "lines";
/// A line's number, as sent.
pub const ID: &str = "id";
/// A line's words, as given back.
pub const TEXT: &str = "text";

/// What the model answers in: every line's number and its words. `lines` and `line` are the
/// label and the instructions of the field of entries and of one line's words.
pub fn schema(lines: (&str, &str), line: (&str, &str)) -> AnalysisSchema {
    let field = |key: &str, (label, instructions): (&str, &str), kind: FieldKind| Field {
        key: key.to_string(),
        label: label.to_string(),
        instructions: instructions.to_string(),
        kind,
        reason: false,
        no_dictionary: false,
        part: None,
    };
    let number = (
        "Number",
        "The line's number, exactly as given, without brackets.",
    );
    let fields = vec![
        field(ID, number, FieldKind::Text),
        field(TEXT, line, FieldKind::Text),
    ];
    AnalysisSchema {
        fields: vec![field(LINES, lines, FieldKind::Entries { fields })],
    }
}

/// A line as it is sent, after its number.
pub fn unit(number: usize, text: &str) -> String {
    format!("[{number}] {text}")
}

/// A line's number as the model gave it, brackets and spaces allowed.
fn number(raw: &str) -> Option<usize> {
    raw.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim()
        .parse()
        .ok()
}

/// The words given back for the lines numbered `sent`, in their order and each on one line.
/// Refused, with the reason, unless every number sent came back once and no other did, nor, if
/// `each_says` something, any empty. `made` is what was asked of the lines (`translated`), for
/// the reason.
pub fn read(
    answers: &[FieldAnswer],
    sent: Range<usize>,
    made: &str,
    each_says: bool,
) -> Result<Vec<String>, String> {
    let entries = answers
        .iter()
        .find(|a| a.key == LINES)
        .map(|a| a.value.entries())
        .ok_or_else(|| format!("the answer has no {made} lines"))?;
    let mut lines: Vec<Option<String>> = vec![None; sent.len()];
    for entry in entries {
        let raw = answer_text(entry, ID);
        let number = number(&raw).filter(|n| sent.contains(n)).ok_or_else(|| {
            format!(
                "the answer gives a line \"{}\" that was not sent",
                raw.trim()
            )
        })?;
        let text = one_line(&answer_text(entry, TEXT));
        if each_says && text.is_empty() {
            return Err(format!("line {number} came back empty"));
        }
        if lines[number - sent.start].replace(text).is_some() {
            return Err(format!("line {number} came back twice"));
        }
    }
    let missing: Vec<String> = sent
        .clone()
        .zip(&lines)
        .filter(|(_, line)| line.is_none())
        .map(|(number, _)| number.to_string())
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "{} of {} lines did not come back {made}: {}",
            missing.len(),
            sent.len(),
            missing.join(", ")
        ));
    }
    Ok(lines.into_iter().flatten().collect())
}
