//! What a record writes in tables and fences: a quick decision's questions, a translation's
//! glossary, an analysis's fields, and a prompt as it is.

use std::fmt::Write as _;

use kalamu_core::{FieldKind, Question, QuestionKind, SetupRequest, glossary};

/// The questions a quick decision asks of each file, with what each answer means.
pub(super) fn questions(out: &mut String, h: &str, setup: &SetupRequest, asked: &[Question]) {
    let set = setup.question_set.as_deref().map(str::trim);
    let named = set.filter(|name| !name.is_empty());
    let _ = writeln!(
        out,
        "- Questions: {}{}",
        asked.len(),
        named.map_or(String::new(), |name| format!(", the set {name}"))
    );
    let _ = writeln!(out, "\n{h}# Questions\n");
    out.push_str("| Question | Answers |\n| --- | --- |\n");
    let described = |answer: &str, means: &str| match means.trim() {
        "" => answer.to_string(),
        means => format!("{answer} ({means})"),
    };
    for question in asked {
        let answers = match &question.kind {
            QuestionKind::YesNo { yes, no } => [("yes", yes), ("no", no)]
                .map(|(answer, means)| described(answer, means.as_deref().unwrap_or_default()))
                .join("; "),
            QuestionKind::Choice { options } => options
                .iter()
                .map(|o| described(&o.id, &o.description))
                .collect::<Vec<_>>()
                .join("; "),
            QuestionKind::Scale { levels } => levels
                .iter()
                .enumerate()
                .map(|(i, level)| format!("{}: {level}", i + 1))
                .collect::<Vec<_>>()
                .join("; "),
        };
        let _ = writeln!(
            out,
            "| {} (`{}`) | {} |",
            cell(&question.instructions),
            question.key,
            cell(&answers)
        );
    }
}

/// The terms of a translation's glossary, each spelling the source may have with its translation.
pub(super) fn glossary_table(out: &mut String, h: &str, terms: &[glossary::Term]) {
    if terms.is_empty() {
        return;
    }
    let _ = writeln!(out, "\n{h}# Glossary\n");
    out.push_str("Each page is sent the terms its text holds, with their translations.\n\n");
    out.push_str("| Term | Translation |\n| --- | --- |\n");
    for term in terms {
        let _ = writeln!(
            out,
            "| {} | {} |",
            cell(&term.written.join(", ")),
            cell(&term.translation)
        );
    }
}

/// One row per field; an entries field's own fields follow it, marked as belonging to it.
pub(super) fn fields_table(out: &mut String, fields: &[kalamu_core::Field], parent: &str) {
    for field in fields {
        let answer = match &field.kind {
            FieldKind::Text => "text".to_string(),
            FieldKind::List { max: Some(max) } => format!("list, at most {max}"),
            FieldKind::List { max: None } => "list".to_string(),
            FieldKind::Choice { values } => format!("one of: {}", values.join(", ")),
            FieldKind::Choices { values } => format!("any of: {}", values.join(", ")),
            FieldKind::Entries { .. } => "entries, each with the fields below".to_string(),
            FieldKind::Cited {
                max, answer: true, ..
            } => format!(
                "answers{}, each with the fields below and the quotations of the text that show it",
                max.map(|max| format!(", at most {max}"))
                    .unwrap_or_default()
            ),
            FieldKind::Cited { max: Some(max), .. } => format!(
                "entries citing the text, at most {max}, each with the fields below and its quotations"
            ),
            FieldKind::Cited { max: None, .. } => {
                "entries citing the text, each with the fields below and its quotations".to_string()
            }
        };
        let _ = writeln!(
            out,
            "| {parent}{} (`{}`) | {} | {} | {} |",
            cell(&field.label),
            field.key,
            cell(&answer),
            cell(&field.instructions),
            if field.reason { "yes" } else { "no" }
        );
        if let FieldKind::Entries { fields } | FieldKind::Cited { fields, .. } = &field.kind {
            fields_table(out, fields, &format!("{parent}{} › ", cell(&field.label)));
        }
    }
}

/// A fence longer than any run of backticks in the text, so a prompt quoting code stays whole,
/// and the text as it is, to its last space, so it matches the fingerprint printed with it.
pub(super) fn fenced(out: &mut String, text: &str) {
    let mut longest = 0;
    let mut run = 0;
    for c in text.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat(longest.max(2) + 1);
    let _ = writeln!(out, "{fence}text\n{text}\n{fence}");
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\r', '\n'], " ")
}
