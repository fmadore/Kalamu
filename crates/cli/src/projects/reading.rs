//! `kalamu-cli projects concordance`, `quotation`, `check-draft` and `timeline`: a project's
//! texts read as a whole, by the code the app's *Search* and *Timeline* use. Nothing is sent.

use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};
use kalamu_core::dated::TimeStep;
use kalamu_projects::{MAX_GROUPS, ProjectView, TimelineGroup};
use kalamu_search::{
    CheckedQuotation, ConcordanceRequest, LineOrder, PageCheck, QuotationReport, TextCoverage,
    TextScope, Verdict,
};
use kalamu_shell::exports::Asked;
use kalamu_shell::quotations::NotChecked;
use serde_json::json;

use super::search::{Review, open_search, refused, tag};
use super::{Ctx, files, find};
use crate::choose;
use crate::exit::{CliError, Code};
use crate::output::Out;

/// Which documents are read, and in which text.
#[derive(Args)]
pub struct Scope {
    /// Only this collection's documents.
    #[arg(long, conflicts_with = "tag")]
    collection: Option<String>,
    /// Only the documents with this tag.
    #[arg(long)]
    tag: Option<String>,
    /// Only the documents dated from this date, as you would write it (1985, "march 1985",
    /// 1985-03-12). One with no date that can be read is left out, and counted.
    #[arg(long, value_name = "DATE")]
    from: Option<String>,
    /// Only the documents dated up to this date.
    #[arg(long, value_name = "DATE")]
    to: Option<String>,
    /// The text of this task (translation, correction…) instead of the documents' own words.
    #[arg(long)]
    task: Option<String>,
    /// Only pages reviewed, or only pages not reviewed.
    #[arg(long, value_enum, default_value_t = Review::Any)]
    review: Review,
}

impl Scope {
    pub(super) fn read(self, view: &ProjectView) -> Result<TextScope, CliError> {
        Ok(TextScope {
            collection: self
                .collection
                .map(|c| find::collection(view, &c))
                .transpose()?,
            tag: self.tag.map(|t| tag(view, &t)).transpose()?,
            from: self.from,
            to: self.to,
            task: self.task.as_deref().map(choose::task).transpose()?,
            review: self.review.into(),
        })
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum Order {
    Document,
    Before,
    After,
    Found,
}

#[derive(Args)]
pub struct ConcordanceArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// A word, or words that stand together; `*` for any letters; `OR` between alternatives.
    #[arg(required = true, value_name = "WORDS")]
    words: Vec<String>,
    /// Find the words within this many words of each other instead of side by side.
    #[arg(long, value_name = "WORDS_APART")]
    near: Option<u32>,
    /// Take letters with and without accents as the same.
    #[arg(long)]
    any_accent: bool,
    /// Tell capitals and small letters apart.
    #[arg(long)]
    case: bool,
    /// Take the spellings of early print as the same (u and v, i and j, ſ and s), and join
    /// words broken across lines.
    #[arg(long)]
    old_spelling: bool,
    /// How many words are shown on each side.
    #[arg(long, default_value_t = 8)]
    context: u32,
    /// The order of the lines.
    #[arg(long, value_enum, default_value_t = Order::Document)]
    order: Order,
    /// How many lines are listed; every occurrence is counted.
    #[arg(long, default_value_t = 100)]
    limit: usize,
    #[command(flatten)]
    scope: Scope,
    /// Write every line to this workbook (.xlsx), with a CSV beside it.
    #[arg(long, value_name = "FILE")]
    export: Option<PathBuf>,
    /// Write the counts by document to this workbook (.xlsx), with a CSV beside it.
    #[arg(long, value_name = "FILE")]
    export_counts: Option<PathBuf>,
}

/// What was read, said after what was found.
pub(super) fn covered(c: &TextCoverage) -> String {
    let mut lines = vec![format!("{} of {} document(s) read", c.read, c.documents)];
    if c.undated > 0 {
        lines.push(format!("{} left out, with no date read", c.undated));
    }
    if c.without_text > 0 {
        lines.push(format!("{} with no text yet", c.without_text));
    }
    if !c.undecided.is_empty() {
        let titles: Vec<&str> = c.undecided.iter().map(|d| d.title.as_str()).collect();
        lines.push(format!(
            "{} left out, read several times with none preferred ({})",
            titles.len(),
            titles.join("; ")
        ));
    }
    if c.pieces_unread > 0 {
        lines.push(format!("{} page(s) or part(s) not read", c.pieces_unread));
    }
    lines.join("; ")
}

/// Every place a word stands in the documents, with the words around it.
pub fn concordance(ctx: &Ctx, args: ConcordanceArgs, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, &args.project)?;
    let request = ConcordanceRequest {
        query: args.words.join(" "),
        near: args.near,
        any_accent: args.any_accent,
        case: args.case,
        old_spelling: args.old_spelling,
        context: args.context,
        order: match args.order {
            Order::Document => LineOrder::Document,
            Order::Before => LineOrder::Before,
            Order::After => LineOrder::After,
            Order::Found => LineOrder::Found,
        },
        scope: args.scope.read(&view)?,
    };
    // Written, the lines are all needed; listed, only the first.
    let limit = args.export.is_none().then_some(args.limit);
    let found = open_search(ctx.shell)?
        .concordance(view.project.id, &request, limit, &|| false, &|_, _| {})
        .map_err(refused)?;
    for line in found.lines.iter().take(args.limit) {
        out.say(
            format!(
                "{}, {}: …{} [{}] {}…",
                line.title,
                line.place(),
                line.before,
                line.words,
                line.after
            ),
            json!({ "event": "concordance_line", "line": line }),
        );
    }
    out.say(
        format!(
            "{} occurrence(s) in {} document(s), of {} words; {}",
            found.total,
            found.documents.len(),
            found.words,
            covered(&found.coverage)
        ),
        json!({
            "event": "concordance_done",
            "total": found.total,
            "words": found.words,
            "documents": found.documents,
            "by_year": found.by_year,
            "by_decade": found.by_decade,
            "company": found.company,
            "coverage": found.coverage,
        }),
    );
    if let Some(file) = &args.export {
        files::table(ctx, file, Asked::Workbook, &found.lines_table(), out)?;
    }
    if let Some(file) = &args.export_counts {
        files::table(ctx, file, Asked::Workbook, &found.documents_table(), out)?;
    }
    Ok(Code::Done)
}

#[derive(Args)]
pub struct QuotationArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// The quotation, with or without its quotation marks; `[...]` where it is cut.
    #[arg(required = true, value_name = "WORDS")]
    words: Vec<String>,
    #[command(flatten)]
    scope: Scope,
}

#[derive(Args)]
pub struct DraftArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// The draft, a Word or LibreOffice file (.docx, .odt); it is only read.
    draft: PathBuf,
    #[command(flatten)]
    scope: Scope,
    /// Write what was found to this workbook (.xlsx), with a CSV and a Word report beside it.
    #[arg(long, value_name = "FILE")]
    export: Option<PathBuf>,
}

/// Looks for one quotation in the documents, and says what differs.
pub fn quotation(ctx: &Ctx, args: QuotationArgs, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, &args.project)?;
    let scope = args.scope.read(&view)?;
    let report = open_search(ctx.shell)?
        .check_quotation(
            view.project.id,
            &args.words.join(" "),
            &scope,
            &|| false,
            &|_, _| {},
        )
        .map_err(refused)?;
    say(&report, out);
    Ok(Code::Done)
}

/// Checks every quotation of a draft.
pub fn check_draft(ctx: &Ctx, args: DraftArgs, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, &args.project)?;
    let scope = args.scope.read(&view)?;
    let search = open_search(ctx.shell)?;
    let draft: &Path = &files::absolute(&args.draft);
    let report = kalamu_shell::quotations::check_draft(
        &search,
        view.project.id,
        draft,
        &scope,
        &|| false,
        &|_, _| {},
    )
    .map_err(|e| match e {
        NotChecked::Draft(e) => CliError::Usage(format!("{}: {e}", draft.display())),
        NotChecked::Search(e) => refused(e),
    })?;
    say(&report, out);
    if let Some(file) = &args.export {
        let file = files::absolute(file);
        let written = kalamu_shell::quotations::write(&file, &report, &ctx.shell.exports);
        files::say_written(&file, written, out)?;
    }
    Ok(Code::Done)
}

fn say(report: &QuotationReport, out: Out) {
    for q in &report.quotations {
        out.say(
            said(q),
            json!({ "event": "quotation_checked", "quotation": q }),
        );
    }
    out.say(
        format!(
            "{} quotation(s): {} exact, {} close, {} differ, {} not found; {}",
            report.quotations.len(),
            report.exact,
            report.close,
            report.differs,
            report.not_found,
            covered(&report.coverage)
        ),
        json!({
            "event": "quotations_done",
            "exact": report.exact,
            "close": report.close,
            "differs": report.differs,
            "not_found": report.not_found,
            "coverage": report.coverage,
        }),
    );
}

/// A quotation's verdict, where it stands, and the words that differ, `draft → source`.
fn said(q: &CheckedQuotation) -> String {
    let verdict = match q.verdict {
        Verdict::Exact => "exact",
        Verdict::Close => "close",
        Verdict::Differs => "differs",
        Verdict::NotFound => "not found",
    };
    let mut out = format!("{}. {verdict}: “{}”", q.number, q.text);
    let Some(f) = &q.found else {
        return out;
    };
    out.push_str(&format!("\n   in {}, {}", f.title, f.place()));
    if f.quoted_there {
        out.push_str(", which quotes it too");
    }
    let page = match f.page {
        Some(PageCheck::Differs) => "another page than the one found",
        Some(PageCheck::Unsure) => "the page numbers differ, to check",
        _ => "",
    };
    if let (false, Some(cited)) = (page.is_empty(), &q.cited) {
        out.push_str(&format!("\n   cited as “{cited}”: {page}"));
    }
    for s in f.stretches.iter().filter(|s| !s.same) {
        let or_none = |text: &str| match text {
            "" => "(nothing)".to_string(),
            text => format!("“{text}”"),
        };
        out.push_str(&format!(
            "\n   {} → {}",
            or_none(&s.draft),
            or_none(&s.source)
        ));
    }
    out
}

#[derive(Args)]
pub struct TimelineArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// Compare this collection; may be given several times, with --tag, five in all.
    #[arg(long)]
    collection: Vec<String>,
    /// Compare the documents with this tag; may be given several times.
    #[arg(long)]
    tag: Vec<String>,
    /// Count by decade instead of by year.
    #[arg(long)]
    decades: bool,
    /// Write the counts to this workbook (.xlsx), with a CSV beside it.
    #[arg(long, value_name = "FILE")]
    export: Option<PathBuf>,
}

/// The documents over time, by the dates their descriptions give.
pub fn timeline(ctx: &Ctx, args: TimelineArgs, out: Out) -> Result<Code, CliError> {
    let view = find::view(ctx, &args.project)?;
    let mut groups = Vec::new();
    for c in &args.collection {
        groups.push(TimelineGroup::Collection {
            id: find::collection(&view, c)?,
        });
    }
    for t in &args.tag {
        groups.push(TimelineGroup::Tag {
            name: tag(&view, t)?,
        });
    }
    if groups.len() > MAX_GROUPS {
        return Err(CliError::Usage(format!(
            "at most {MAX_GROUPS} collections and tags are compared"
        )));
    }
    let step = if args.decades {
        TimeStep::Decade
    } else {
        TimeStep::Year
    };
    let found = ctx
        .projects
        .timeline(view.project.id, &groups, step)
        .map_err(find::refused)?;
    for s in &found.series {
        let name = s.name.as_deref().unwrap_or("Whole project");
        let mut lines = vec![format!("{name}: {} document(s)", s.documents)];
        for b in &s.bars {
            let uncertain = match b.uncertain {
                0 => String::new(),
                n => format!(" ({n} uncertain)"),
            };
            let decade = if args.decades { "s" } else { "" };
            lines.push(format!(
                "  {}{decade}: {}{uncertain}",
                b.start,
                b.documents.len()
            ));
        }
        for (what, documents) in [
            ("over a longer range", &s.ranges),
            ("undated", &s.undated),
            ("with a date not read", &s.unread),
        ] {
            if !documents.is_empty() {
                lines.push(format!("  {what}: {}", documents.len()));
            }
        }
        out.say(
            lines.join("\n"),
            json!({ "event": "timeline", "step": found.step, "series": s }),
        );
    }
    if let Some(file) = &args.export {
        files::table(ctx, file, Asked::Workbook, &found.table(), out)?;
    }
    Ok(Code::Done)
}
