//! The comparison table in lines: what is compared, how far each analysis read it, then the
//! documents, each with what became of it. With `--json`, a line for the table and one for each
//! document, which the app's page is made from too.

use kalamu_core::analysis::cited::{CitedEntry, said_by};
use kalamu_core::{Field, FieldAnswer, FieldKind, FieldValue, TagDecision};
use kalamu_projects::{
    AnswerMatrix, MatrixAnalysis, MatrixCell, MatrixColumn, MatrixCounts, MatrixDecision,
    MatrixPage, MatrixReading, MatrixRow, MatrixSource, MatrixState,
};
use serde_json::json;

use crate::output::{Out, short};
use crate::shell::Shell;

/// Between what one answer says of one thing.
const BETWEEN: &str = " · ";

pub(super) fn matrix(shell: &Shell, matrix: AnswerMatrix, answers: bool, out: Out) {
    let (project, collection) = (matrix.project.clone(), matrix.collection.clone());
    let page = matrix.page(0, u32::MAX);
    let shown: Vec<&MatrixAnalysis> = page.analyses.iter().filter(|a| a.shown).collect();
    let of = collection
        .as_ref()
        .map_or_else(String::new, |c| format!(", collection “{}”", c.name));
    out.say(
        format!("“{}”{of}: {}", project.name, selected(&page)),
        json!({
            "event": "matrix",
            "project": project.id,
            "name": project.name,
            "collection": collection,
            "decision": page.decision,
            "decisions": page.decisions,
            "selected": page.selected,
            "kept": page.kept,
            "analyses": page.analyses,
        }),
    );
    if page.analyses.is_empty() {
        out.note("No analysis has read these documents.");
    }
    for a in &page.analyses {
        analysis(shell, a, &project.name, out);
    }
    if page.kept < page.selected {
        out.note(format!("{} of them as asked:", page.kept));
    }
    for row in &page.rows {
        out.say(
            document(row, &shown),
            json!({ "event": "matrix_document", "document": row }),
        );
        if answers {
            for (analysis, reading) in shown.iter().zip(&row.readings) {
                said(analysis, reading, shown.len() > 1, out);
            }
        }
    }
}

/// How many documents are compared, of how many, and by which decision.
fn selected(page: &MatrixPage) -> String {
    let d = &page.decisions;
    let decided = format!(
        "{} kept, {} set aside, {} undecided",
        d.kept, d.set_aside, d.undecided
    );
    match page.decision {
        MatrixDecision::All => format!("all {} document(s) ({decided})", d.all),
        of => {
            let of = match of {
                MatrixDecision::Kept => "kept",
                MatrixDecision::SetAside => "set aside",
                MatrixDecision::Undecided | MatrixDecision::All => "undecided",
            };
            format!(
                "the {} document(s) {of}, of {} ({decided})",
                page.selected, d.all
            )
        }
    }
}

/// An analysis: how far it read the documents, and, for one shown, the ways it read them where
/// there are several, its columns, and how to have it read those it lacks.
fn analysis(shell: &Shell, a: &MatrixAnalysis, project: &str, out: Out) {
    let question = a.question.as_deref();
    let question = question.map_or_else(String::new, |q| format!(" ({q})"));
    out.note(format!(
        "{} {}  {}{question}: {}",
        if a.shown { "*" } else { " " },
        a.id,
        a.name,
        became(&a.counts)
    ));
    if !a.shown {
        return;
    }
    if a.kinds.len() > 1 {
        for kind in &a.kinds {
            let version = a
                .versions
                .iter()
                .position(|v| v.fingerprint == kind.version);
            let version = match (a.versions.len(), version) {
                (1, _) => String::new(),
                (_, Some(0)) => format!(", prompt {} (the newest)", kind.version),
                _ => format!(", prompt {}", kind.version),
            };
            let stands = if kind.stands {
                "; it stands where a document was read several times"
            } else {
                ""
            };
            out.note(format!(
                "    reading {}  {}{version}: {} document(s){stands}",
                kind.id, kind.model, kind.documents
            ));
        }
    }
    for column in a.columns.iter().filter(|c| c.shown) {
        out.note(format!(
            "    column  {}: {} answer(s){}",
            column.field.label.trim(),
            column.answered,
            values(column)
        ));
    }
    let more = [
        (a.lacking.len(), " --lacking"),
        (a.outdated.len(), " --lacking --outdated"),
    ];
    if more.iter().all(|(n, _)| *n == 0) {
        return;
    }
    let read = |outdated: bool| match (&a.pipeline_id, outdated) {
        (Some(id), _) => {
            let named = shell
                .pipelines
                .get(id)
                .map_or_else(|_| id.clone(), |p| p.name);
            let more = more[usize::from(outdated)].1;
            format!("`kalamu-cli projects continue \"{project}\" --pipeline \"{named}\"{more}`")
        }
        (None, _) => "a saved pipeline that asks it, with `projects continue`,".into(),
    };
    if !a.lacking.is_empty() {
        out.note(format!(
            "    {} document(s) lack it, or changed since: {} reads them",
            a.lacking.len(),
            read(false)
        ));
    }
    if !a.outdated.is_empty() {
        out.note(format!(
            "    {} document(s) were read under an earlier version of its prompt: {} reads them \
             again too",
            a.outdated.len(),
            read(true)
        ));
    }
}

/// How many documents each state is said of, those of none left out.
fn became(n: &MatrixCounts) -> String {
    let of = |all: &[(u32, MatrixState)]| -> Vec<String> {
        let some = all.iter().filter(|(n, _)| *n > 0);
        some.map(|(n, state)| format!("{n} {}", words(*state)))
            .collect()
    };
    let first = of(&[
        (n.read, MatrixState::Read),
        (n.to_choose, MatrixState::ToChoose),
        (n.waiting, MatrixState::Waiting),
        (n.failed, MatrixState::Failed),
        (n.not_read, MatrixState::NotRead),
    ]);
    let read = of(&[
        (n.incomplete, MatrixState::Incomplete),
        (n.changed, MatrixState::Changed),
        (n.earlier_version, MatrixState::EarlierVersion),
        (n.to_review, MatrixState::ToReview),
        (n.reviewed, MatrixState::Reviewed),
    ]);
    match (first.is_empty(), read.is_empty()) {
        (true, _) => "no document".into(),
        (_, true) => first.join(", "),
        _ => format!("{}; of those read, {}", first.join(", "), read.join(", ")),
    }
}

fn words(state: MatrixState) -> &'static str {
    match state {
        MatrixState::Read => "read",
        MatrixState::ToChoose => "read several times, no reading chosen",
        MatrixState::Waiting => "waiting to be read",
        MatrixState::Failed => "could not be read",
        MatrixState::NotRead => "not read",
        MatrixState::Incomplete => "incomplete",
        MatrixState::Changed => "changed since",
        MatrixState::EarlierVersion => "under an earlier version of the prompt",
        MatrixState::ToReview => "to review",
        MatrixState::Reviewed => "reviewed",
    }
}

/// The choices of a column that some document answered, each with how many did.
fn values(column: &MatrixColumn) -> String {
    let own = match &column.field.kind {
        FieldKind::Cited { fields, .. } => fields.as_slice(),
        _ => &[],
    };
    let label = |of: &str| {
        let own = own.iter().find(|f| of.ends_with(&format!(".{}", f.key)));
        own.map_or("", |f| f.label.trim())
    };
    let mut groups: Vec<(&str, Vec<String>)> = Vec::new();
    for value in column.values.iter().filter(|v| v.documents > 0) {
        let label = label(&value.of);
        let said = format!("{} {}", value.value, value.documents);
        match groups.iter_mut().find(|(of, _)| *of == label) {
            Some((_, values)) => values.push(said),
            None => groups.push((label, vec![said])),
        }
    }
    let groups: Vec<String> = groups
        .into_iter()
        .map(|(of, values)| match of {
            "" => values.join(", "),
            of => format!("{of}: {}", values.join(", ")),
        })
        .collect();
    match groups.is_empty() {
        true => String::new(),
        false => format!(" ({})", groups.join("; ")),
    }
}

/// A document in a line: who wrote it and when, its title and its key, and what became of it.
fn document(row: &MatrixRow, shown: &[&MatrixAnalysis]) -> String {
    let mut who = row.authors.join(", ");
    if let Some(year) = &row.year {
        who = format!("{who} {year}").trim().to_string();
    }
    let mut out = match who.is_empty() {
        true => format!("“{}”", row.title),
        false => format!("{who}, “{}”", row.title),
    };
    if let Some(key) = &row.citation_key {
        out.push_str(&format!(" [{key}]"));
    }
    match row.decision {
        Some(TagDecision::Keep) => out.push_str(", kept"),
        Some(TagDecision::SetAside) => out.push_str(", set aside"),
        Some(TagDecision::Both) => out.push_str(", tagged both kept and set aside"),
        None => {}
    }
    for (analysis, reading) in shown.iter().zip(&row.readings) {
        let of = match shown.len() {
            1 => String::new(),
            _ => format!("{} ", analysis.name),
        };
        out.push_str(&format!(": {of}{}", became_of(reading)));
    }
    out
}

/// What became of a document read, or not, by an analysis.
fn became_of(reading: &MatrixReading) -> String {
    let mut out: Vec<String> = Vec::new();
    for state in &reading.states {
        out.push(match state {
            MatrixState::ToChoose => {
                let from: Vec<String> = reading.others.iter().map(source).collect();
                format!("{}: {}", words(*state), from.join(" or "))
            }
            MatrixState::Incomplete => {
                let missing = |what: &str, of: &[u32]| {
                    let of: Vec<String> = of.iter().map(u32::to_string).collect();
                    (!of.is_empty()).then(|| format!("{what} {}", of.join(", ")))
                };
                let missing = [
                    missing("page(s)", &reading.missing),
                    missing("part(s)", &reading.parts_failed),
                ];
                let missing: Vec<String> = missing.into_iter().flatten().collect();
                format!("without {}", missing.join(" and "))
            }
            _ => words(*state).to_string(),
        });
    }
    out.join(", ")
}

/// A reading by its model, the version of its prompt and its job.
fn source(of: &MatrixSource) -> String {
    format!(
        "{} (prompt {}, job {} “{}”)",
        of.model,
        of.version,
        short(of.job_id),
        of.job_name
    )
}

/// A document's answers, a line each, with the passages that show them below.
fn said(analysis: &MatrixAnalysis, reading: &MatrixReading, named: bool, out: Out) {
    if let Some(of) = reading.of.as_ref().filter(|_| !reading.cells.is_empty()) {
        let named = if named {
            analysis.name.as_str()
        } else {
            "answered"
        };
        out.note(format!("    {named} by {}", source(of)));
    }
    let columns = analysis.columns.iter().filter(|c| c.shown);
    for (column, cell) in columns.zip(&reading.cells) {
        let label = column.field.label.trim();
        match cell {
            MatrixCell::NotAsked => {
                out.note(format!(
                    "    {label}: not asked by this version of the prompt"
                ));
            }
            MatrixCell::NoAnswer => out.note(format!("    {label}: no answer")),
            MatrixCell::Answer { answer, corrected } => {
                let corrected = if *corrected { " (corrected)" } else { "" };
                answered(&column.field, answer, corrected, out);
            }
        }
    }
}

fn answered(field: &Field, answer: &FieldAnswer, corrected: &str, out: Out) {
    let label = field.label.trim();
    let (FieldKind::Cited { fields, .. }, FieldValue::Cited(cited)) = (&field.kind, &answer.value)
    else {
        out.note(format!("    {label}{corrected}: {}", answer.value.joined()));
        if let Some(reason) = &answer.reason {
            out.note(format!("        because {reason}"));
        }
        return;
    };
    out.note(format!("    {label}{corrected}:"));
    for entry in &cited.entries {
        entry_said(fields, entry, out);
    }
    // `dropped` counts them all, `unsupported` those whose words were kept.
    let apart = cited.unsupported.len().max(cited.dropped as usize);
    if apart > 0 {
        out.note(format!(
            "      {apart} answer(s) no passage of the text shows, set apart in the review"
        ));
    }
}

fn entry_said(fields: &[Field], entry: &CitedEntry, out: Out) {
    let said = fields.iter().filter_map(|field| {
        let answer = entry.answers.iter().find(|a| a.key == field.key)?;
        let value = answer.value.joined();
        (!value.trim().is_empty()).then(|| format!("{}: {value}", field.label.trim()))
    });
    let said: Vec<String> = said.collect();
    if !said.is_empty() {
        out.note(format!("      {}", said.join(BETWEEN)));
    }
    for passage in &entry.evidence {
        let place = said_by(passage);
        let place = match place.is_empty() {
            true => String::new(),
            false => format!(" ({place})"),
        };
        out.note(format!("        “{}”{place}", passage.quote));
    }
}
