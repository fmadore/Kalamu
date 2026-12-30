//! `kalamu-cli projects reuse`: the passages a document of a project shares with the others
//! (#672), found by the code the app's *Reused passages* uses, and what the researcher says of
//! each. Which text came first, and who wrote it, is never said: nothing here knows. Nothing is
//! sent.

use std::path::PathBuf;

use clap::{Args, Subcommand, ValueEnum};
use kalamu_core::ReuseVerdict;
use kalamu_projects::ProjectView;
use kalamu_search::{
    DecidedReuse, ReuseKind, ReuseReport, ReuseRequest, ReuseSaid, ReusedPassage, decisions_table,
    reuse_pages,
};
use kalamu_shell::exports::Asked;
use serde_json::json;

use super::reading::{Scope, covered};
use super::search::{open_search, refused};
use super::{Ctx, files, find};
use crate::exit::{CliError, Code};
use crate::output::Out;

/// How many of a passage's words, and of the places where its two texts differ, a line shows;
/// the export and `--json` have them all.
const WORDS_SHOWN: usize = 30;
const DIFFERENCES_SHOWN: usize = 6;

#[derive(Subcommand)]
pub(super) enum ReuseAction {
    /// List the passages a document shares with the others, the most telling first, each under
    /// the code `decide` takes.
    Find(Box<FindArgs>),
    /// Say what a passage is, or take back what you said of it. Both texts are kept with it as
    /// they are now: once one of them is corrected there, the decision says so.
    Decide(Box<DecideArgs>),
    /// List what you said of the project's passages, and those whose text changed since.
    Decisions {
        /// Write them to this workbook (.xlsx), with a CSV beside it.
        #[arg(long, value_name = "FILE")]
        export: Option<PathBuf>,
    },
}

/// Which passages are looked for.
#[derive(Args)]
pub(super) struct Sought {
    /// The document, by title or file name (any case) or the first characters of its id.
    document: String,
    /// Only this passage of it: some of its words, as they stand in its text.
    #[arg(long, value_name = "WORDS")]
    passage: Option<String>,
    /// The fewest words two texts must share in one stretch, 8 at the least: 25 otherwise, or
    /// half the words of a short passage.
    #[arg(long, value_name = "WORDS")]
    least: Option<u32>,
    #[command(flatten)]
    scope: Scope,
}

#[derive(Args)]
pub(super) struct FindArgs {
    #[command(flatten)]
    sought: Sought,
    /// How many passages are listed; all are counted.
    #[arg(long, default_value_t = 20)]
    limit: usize,
    /// Write the passages found to this workbook (.xlsx), with a CSV beside it.
    #[arg(long, value_name = "FILE")]
    export: Option<PathBuf>,
}

#[derive(Args)]
pub(super) struct DecideArgs {
    #[command(flatten)]
    sought: Sought,
    /// The passage: the code `find` lists it under, given the same options.
    code: String,
    /// What it is; `clear` to take back what was said.
    verdict: Verdict,
    /// A note kept with it.
    #[arg(long, default_value = "")]
    note: String,
}

#[derive(Clone, Copy, ValueEnum)]
enum Verdict {
    LikelyReuse,
    Boilerplate,
    Unrelated,
    Undecided,
    Clear,
}

impl From<Verdict> for Option<ReuseVerdict> {
    fn from(asked: Verdict) -> Self {
        match asked {
            Verdict::LikelyReuse => Some(ReuseVerdict::LikelyReuse),
            Verdict::Boilerplate => Some(ReuseVerdict::Boilerplate),
            Verdict::Unrelated => Some(ReuseVerdict::Unrelated),
            Verdict::Undecided => Some(ReuseVerdict::Undecided),
            Verdict::Clear => None,
        }
    }
}

pub(super) fn dispatch(
    ctx: &Ctx,
    project: &str,
    action: ReuseAction,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, project)?;
    match action {
        ReuseAction::Find(asked) => look(ctx, &view, *asked, out),
        ReuseAction::Decide(asked) => decide(ctx, &view, *asked, out),
        ReuseAction::Decisions { export } => decisions(ctx, &view, export, out),
    }
}

impl Sought {
    fn request(self, view: &ProjectView) -> Result<ReuseRequest, CliError> {
        Ok(ReuseRequest {
            document: find::document(view, &self.document)?,
            passage: self.passage,
            scope: self.scope.read(view)?,
            least: self.least,
        })
    }
}

fn found(ctx: &Ctx, view: &ProjectView, request: &ReuseRequest) -> Result<ReuseReport, CliError> {
    open_search(ctx.shell)?
        .reused(view.project.id, request, &|| false, &|_, _| {})
        .map_err(refused)
}

fn look(ctx: &Ctx, view: &ProjectView, asked: FindArgs, out: Out) -> Result<Code, CliError> {
    let report = found(ctx, view, &asked.sought.request(view)?)?;
    for (n, passage) in report.passages.iter().take(asked.limit).enumerate() {
        out.say(
            described(n + 1, passage),
            json!({ "event": "reuse_passage", "passage": passage }),
        );
    }
    let listed = report.passages.len().min(asked.limit);
    let more = if listed < report.found as usize {
        format!(" ({listed} listed)")
    } else {
        String::new()
    };
    out.say(
        format!(
            "{} passage(s) of {} words or more shared with {} other document(s){more}, of {} \
             words looked for; at most {} other words between two parts the same; {}",
            report.found,
            report.least,
            report.documents,
            report.words,
            report.gap,
            covered(&report.coverage)
        ),
        json!({
            "event": "reuse_done",
            "document_id": report.document_id,
            "title": report.title,
            "words": report.words,
            "found": report.found,
            "documents": report.documents,
            "listed": listed,
            "least": report.least,
            "gap": report.gap,
            "coverage": report.coverage,
        }),
    );
    if let Some(file) = &asked.export {
        files::table(ctx, file, Asked::Workbook, &report.table(), out)?;
    }
    Ok(Code::Done)
}

fn decide(ctx: &Ctx, view: &ProjectView, asked: DecideArgs, out: Out) -> Result<Code, CliError> {
    let request = asked.sought.request(view)?;
    let report = found(ctx, view, &request)?;
    let code = asked.code.trim().to_lowercase();
    let mut named = report.passages.iter().filter(|p| p.id.starts_with(&code));
    let passage = match (named.next(), named.next()) {
        (Some(passage), None) if !code.is_empty() => passage.clone(),
        (None, _) => {
            return Err(CliError::NotFound(format!(
                "no passage “{code}” with these options: `kalamu-cli projects reuse \"{}\" find` \
                 lists them",
                view.project.name
            )));
        }
        _ => {
            return Err(CliError::Usage(format!(
                "several passages answer to “{code}”: give more of the code"
            )));
        }
    };
    let said = ReuseSaid {
        task: request.scope.task,
        verdict: asked.verdict.into(),
        note: asked.note,
        passage,
    };
    let mark = open_search(ctx.shell)?
        .say_reused(view.project.id, &said)
        .map_err(refused)?;
    let what = match said.verdict {
        Some(verdict) => verdict.as_words(),
        None => "nothing said",
    };
    let passage = &said.passage;
    out.say(
        format!(
            "“{}” and “{}”, {} words the same: {what}",
            passage.own.title, passage.other.title, passage.shared
        ),
        json!({
            "event": "reuse_decided",
            "passage": passage.id,
            "document_id": passage.own.document_id,
            "other_document_id": passage.other.document_id,
            "mark": mark,
        }),
    );
    Ok(Code::Done)
}

fn decisions(
    ctx: &Ctx,
    view: &ProjectView,
    export: Option<PathBuf>,
    out: Out,
) -> Result<Code, CliError> {
    let decided = open_search(ctx.shell)?
        .reuse_decisions(view.project.id, &|| false, &|_, _| {})
        .map_err(refused)?;
    for d in &decided {
        out.say(said(d), json!({ "event": "reuse_decision", "decided": d }));
    }
    let changed = decided.iter().filter(|d| d.changed).count();
    out.say(
        format!(
            "{} decision(s), {changed} on a text that changed since",
            decided.len()
        ),
        json!({
            "event": "reuse_decisions_done",
            "decisions": decided.len(),
            "changed": changed,
        }),
    );
    if let Some(file) = &export {
        files::table(ctx, file, Asked::Workbook, &decisions_table(&decided), out)?;
    }
    Ok(Code::Done)
}

/// A passage in a few lines: both documents, how much each shares, how it begins, where the two
/// texts differ, and what was said of it.
fn described(n: usize, p: &ReusedPassage) -> String {
    let dated = |date: &Option<String>| match date {
        Some(date) => format!(" ({date})"),
        None => String::new(),
    };
    let (own, other) = (&p.own, &p.other);
    let mut out = format!(
        "{n}. [{}] {}{}, at {}: {} words the same, {} nearly\n   {} % of the {} words looked for, \
         at {} here; {} % of its own {}",
        p.id,
        other.title,
        dated(&other.date),
        other.place(),
        p.shared,
        p.near,
        own.share,
        own.of,
        own.place(),
        other.share,
        other.of,
    );
    out.push_str(&format!("\n   “{}”", beginning(&p.text(false))));
    let differing: Vec<_> = p
        .stretches
        .iter()
        .filter(|s| s.kind != ReuseKind::Same)
        .collect();
    for s in differing.iter().take(DIFFERENCES_SHOWN) {
        out.push_str(&format!("\n   {} → {}", or_none(&s.own), or_none(&s.other)));
    }
    if differing.len() > DIFFERENCES_SHOWN {
        let more = differing.len() - DIFFERENCES_SHOWN;
        out.push_str(&format!("\n   and {more} more place(s) where they differ"));
    }
    let mut about = Vec::new();
    if other.quoted {
        about.push("between quotation marks there".to_string());
    }
    if p.also_in > 0 {
        about.push(format!("also in {} other document(s)", p.also_in));
    }
    match &p.mark {
        Some(m) => {
            let on = m.decided_at.utc_date();
            let changed = if m.changed {
                " of a text that changed since"
            } else {
                ""
            };
            let note = match m.note.as_str() {
                "" => String::new(),
                note => format!(" ({note})"),
            };
            about.push(format!(
                "{}, said on {on}{changed}{note}",
                m.verdict.as_words()
            ));
        }
        None if p.known_boilerplate => {
            about.push("words said to be boilerplate elsewhere".to_string());
        }
        None => {}
    }
    if !about.is_empty() {
        out.push_str(&format!("\n   {}", about.join("; ")));
    }
    out
}

fn said(d: &DecidedReuse) -> String {
    let (own, other) = (&d.decision.own, &d.decision.other);
    let changed = if d.changed {
        ", on a text that changed since"
    } else {
        ""
    };
    let note = match d.decision.note.as_str() {
        "" => String::new(),
        note => format!("\n   {note}"),
    };
    format!(
        "{} ({}{changed}): {}, at {}, and {}, at {}: {} words the same{note}",
        d.decision.verdict.as_words(),
        d.decision.decided_at.utc_date(),
        d.own.title,
        reuse_pages(own),
        d.other.title,
        reuse_pages(other),
        d.decision.shared,
    )
}

fn or_none(text: &str) -> String {
    match text.trim() {
        "" => "(nothing)".to_string(),
        text => format!("“{}”", beginning(text)),
    }
}

/// The first words of a text, on one line.
fn beginning(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let shown = words.len().min(WORDS_SHOWN);
    let cut = if shown < words.len() { "…" } else { "" };
    format!("{}{cut}", words[..shown].join(" "))
}
