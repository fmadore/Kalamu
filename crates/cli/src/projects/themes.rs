//! `kalamu-cli projects themes`: a project's themes across its interviews, as the *Themes* tab
//! shows them, by the same code (`kalamu_projects`'s matrix, read through `crates/shell/src/themes.rs`):
//! the Case × Theme matrix listed and written as a table, its quotations too; a theme
//! synthesised across interviews and the next interview's brief, each with its estimate first,
//! sent through the engine's one path for a project's calls (a project kept on this computer
//! refused, the month's ceiling, the cache, the ledger), and only once the researcher agreed to
//! send to the model's provider, in the app's Settings or for this run.

use std::path::PathBuf;

use clap::Subcommand;
use kalamu_core::project_answer::AnswerOutcome;
use kalamu_core::{ProjectId, ProviderId};
use kalamu_engine::{CrossInterviewEstimate, NextInterviewRequest, ThemeSynthesisRequest};
use kalamu_projects::{ThemeMatrix, theme_matrix_table, theme_quotations_table};
use serde_json::json;

use super::search::wait;
use super::{Ctx, find};
use crate::choose;
use crate::commands::confirmed;
use crate::exit::{CliError, Code};
use crate::output::{Out, usd};
use crate::shell::Shell;
use kalamu_shell::exports::Asked;
use kalamu_shell::projects::NotRead;
use kalamu_shell::themes::{self as shared, BriefAsked};

#[derive(Subcommand)]
pub enum ThemesAction {
    /// Write the Case × Theme matrix as a workbook with a CSV beside it.
    ExportMatrix {
        /// The workbook to write (.xlsx is added); the CSV goes beside it.
        file: PathBuf,
    },
    /// Write the quotations of every theme, or of one, as a workbook with a CSV beside it.
    ExportQuotations {
        /// The workbook to write (.xlsx is added); the CSV goes beside it.
        file: PathBuf,
        /// Only this theme's quotations, by its name as the matrix lists it.
        #[arg(long)]
        theme: Option<String>,
    },
    /// Synthesise a theme across the interviews, its quotations checked word for word; with
    /// --estimate, only say what it would send and cost.
    Synthesise {
        /// The theme, by its name as the matrix lists it (any case).
        theme: String,
        #[command(flatten)]
        model: ModelArgs,
        /// Ask for contradictions, dissenting voices and caveats first.
        #[arg(long)]
        counter_reading: bool,
    },
    /// Prepare a brief for the next interview from what the interviews cover; with --estimate,
    /// only say what it would send and cost.
    NextInterview {
        #[command(flatten)]
        model: ModelArgs,
        /// The research question.
        #[arg(long)]
        question: Option<String>,
        /// The interview guide, one topic a line, read from a file (- for the standard input).
        #[arg(long, value_name = "FILE")]
        guide: Option<PathBuf>,
        /// A lead to follow up, repeated.
        #[arg(long = "lead", value_name = "LEAD")]
        leads: Vec<String>,
    },
}

/// The model a synthesis or a brief is written by, and what the run may send.
#[derive(clap::Args)]
pub struct ModelArgs {
    /// The model, as `models --task analysis` lists it: its id, or provider/id.
    #[arg(long)]
    pub(crate) model: String,
    /// The language to write in (a name or a code); otherwise the interface language set in
    /// the app's Settings, as the app writes it.
    #[arg(long)]
    pub(crate) language: Option<String>,
    /// Only say what it would send and cost; nothing is sent.
    #[arg(long)]
    pub(crate) estimate: bool,
    /// Agree, for this run only, to send to providers you have not agreed to in the app. It sends
    /// the quotations to the model's provider.
    #[arg(long, visible_alias = "yes", short = 'y')]
    pub(crate) allow_send: bool,
}

/// The matrix's refusal as the command line says it.
fn not_read(e: NotRead) -> CliError {
    match e {
        NotRead::Project(e) => find::refused(e),
        NotRead::Engine(e) => e.into(),
        NotRead::Dictionary(e) => CliError::Other(e.to_string()),
    }
}

fn matrix(ctx: &Ctx, project: ProjectId) -> Result<ThemeMatrix, CliError> {
    let store = ctx.shell.store.clone();
    let dictionary = kalamu_dictionary::Dictionary::new(store.clone(), store.clone(), store);
    shared::matrix(&ctx.projects, &dictionary, project).map_err(not_read)
}

/// Runs `kalamu-cli projects themes <project> [action]`.
pub fn dispatch(
    ctx: &Ctx,
    project: &str,
    action: Option<ThemesAction>,
    out: Out,
) -> Result<Code, CliError> {
    let project = find::project(ctx, project)?;
    let matrix = matrix(ctx, project.id)?;
    match action {
        None => list(&matrix, out),
        Some(ThemesAction::ExportMatrix { file }) => super::files::table(
            ctx,
            &file,
            Asked::Workbook,
            &theme_matrix_table(&matrix),
            out,
        ),
        Some(ThemesAction::ExportQuotations { file, theme }) => {
            let theme = theme
                .map(|t| row(&matrix, &t).map(|r| r.name.clone()))
                .transpose()?;
            let table = theme_quotations_table(&matrix, theme.as_deref());
            super::files::table(ctx, &file, Asked::Workbook, &table, out)
        }
        Some(ThemesAction::Synthesise {
            theme,
            model,
            counter_reading,
        }) => {
            let request = synthesis_request(
                ctx.shell,
                project.id,
                &matrix,
                &theme,
                &model,
                counter_reading,
            )?;
            synthesise(ctx.shell, request, model.estimate, model.allow_send, out)
        }
        Some(ThemesAction::NextInterview {
            model,
            question,
            guide,
            leads,
        }) => {
            let guide = guide.map(|g| super::files::read_text(&g)).transpose()?;
            let request = brief_request(
                ctx.shell, project.id, &matrix, &model, question, guide, leads,
            )?;
            brief(ctx.shell, request, model.estimate, model.allow_send, out)
        }
    }
}

/// What synthesising `theme` sends, built as the app builds it (`kalamu_shell::themes`): written in
/// the language asked, else the interface's as Settings gives it.
pub(crate) fn synthesis_request(
    shell: &Shell,
    project: ProjectId,
    matrix: &ThemeMatrix,
    theme: &str,
    model: &ModelArgs,
    counter_reading: bool,
) -> Result<ThemeSynthesisRequest, CliError> {
    let row = row(matrix, theme)?;
    let (provider, id) = analysis_model(shell, &model.model)?;
    Ok(shared::synthesis_request(
        project,
        row,
        shared::language(model.language.clone(), &shell.settings.language),
        provider,
        id,
        counter_reading,
    ))
}

/// What the next interview's brief sends, built as the app builds it (`kalamu_shell::themes`).
pub(crate) fn brief_request(
    shell: &Shell,
    project: ProjectId,
    matrix: &ThemeMatrix,
    model: &ModelArgs,
    question: Option<String>,
    guide: Option<String>,
    leads: Vec<String>,
) -> Result<NextInterviewRequest, CliError> {
    let (provider, id) = analysis_model(shell, &model.model)?;
    Ok(shared::brief_request(
        project,
        matrix,
        BriefAsked {
            research_question: question,
            guide,
            leads,
            language: shared::language(model.language.clone(), &shell.settings.language),
            provider,
            model: id,
        },
    ))
}

/// The themes, each with the interviews that raise it and its quotations; then the guide's
/// themes no interview raised.
fn list(matrix: &ThemeMatrix, out: Out) -> Result<Code, CliError> {
    if matrix.themes.is_empty() {
        out.note(
            "No themes yet: an analysis whose prompt lists themes with quotations, tied to the \
             project's documents, fills the matrix",
        );
    }
    for row in &matrix.themes {
        out.say(
            format!(
                "{}: {} interview(s), {} quotation(s)",
                row.name, row.document_count, row.quotation_count
            ),
            json!({
                "event": "theme",
                "name": row.name,
                "documents": row.document_count,
                "quotations": row.quotation_count,
            }),
        );
    }
    for (theme, documents) in &matrix.absent_guide_themes {
        out.say(
            format!(
                "{theme}: in the guide, raised in none of {} interview(s)",
                documents.len()
            ),
            json!({ "event": "absent_guide_theme", "name": theme, "documents": documents }),
        );
    }
    out.say(
        format!(
            "{} theme(s) over {} document(s)",
            matrix.themes.len(),
            matrix.documents.len()
        ),
        json!({
            "event": "theme_matrix",
            "project": matrix.project_id,
            "documents": matrix.documents.len(),
            "themes": matrix.themes.len(),
        }),
    );
    Ok(Code::Done)
}

/// The matrix's row named `asked`, by its name or in any case (`kalamu_shell::themes::row`).
fn row<'a>(
    matrix: &'a ThemeMatrix,
    asked: &str,
) -> Result<&'a kalamu_projects::ThemeRow, CliError> {
    shared::row(matrix, asked).ok_or_else(|| {
        CliError::NotFound(format!(
            "no theme “{asked}”: `kalamu-cli projects themes <project>` lists them"
        ))
    })
}

/// The model named, as a provider and an id; whether it can write an analysis of text is the
/// engine's to say, in the estimate.
fn analysis_model(shell: &Shell, asked: &str) -> Result<(ProviderId, String), CliError> {
    let catalog = shell.engine.catalog();
    let model = choose::model(&catalog, asked)?;
    Ok((model.provider.clone(), model.id.clone()))
}

/// Refuses text that would go to `provider` without the researcher's consent, given in the
/// app's Settings or, for this run only and never written, by `allow_send` or their answer at
/// a terminal; `what` says what would be sent. A provider the engine does not know is refused.
pub(super) fn agree_to_send(
    shell: &Shell,
    provider: &ProviderId,
    what: &str,
    allow_send: bool,
    out: Out,
) -> Result<(), CliError> {
    let ask = kalamu_shell::consent::to_ask(&shell.engine, vec![provider.clone()])?;
    if ask.is_empty() {
        return Ok(());
    }
    if !allow_send {
        let catalog = shell.engine.catalog();
        let name = catalog
            .providers
            .iter()
            .find(|p| p.id == *provider)
            .map_or_else(|| provider.as_str().to_string(), |p| p.name.clone());
        if !confirmed(
            out,
            &format!("This sends {what} to {name}. Send it? [y/N] "),
        ) {
            return Err(CliError::SendRefused(format!(
                "this sends {what} to {name}, which you have not agreed to in Kalamu: run \
                 again with --allow-send to agree for this run"
            )));
        }
    }
    // For this run alone, as the engine's own check reads it.
    shell.agree_for_now(&ask);
    Ok(())
}

fn estimated(estimate: &CrossInterviewEstimate, items: &str, out: Out) {
    let cost = if estimate.cached {
        "already written: shown again at no cost".to_string()
    } else if estimate.offline {
        "on this computer, nothing sent".to_string()
    } else {
        format!("about {}", usd(estimate.usd))
    };
    out.say(
        format!(
            "Sends {} {items} ({} characters): {cost}",
            estimate.items, estimate.chars
        ),
        json!({ "event": "estimate", "estimate": estimate }),
    );
}

/// The checks before a project's call is sent, the app's order: a project kept on this
/// computer, then consent. The engine asks the first again on its one path.
fn may_send(
    shell: &Shell,
    project: ProjectId,
    provider: &ProviderId,
    what: &str,
    allow_send: bool,
    out: Out,
) -> Result<(), CliError> {
    shell
        .engine
        .check_kept_project_provider(project, provider)?;
    agree_to_send(shell, provider, what, allow_send, out)
}

/// A theme synthesised across interviews: its estimate, then, unless `estimate_only`, the call
/// once it may be sent.
pub(crate) fn synthesise(
    shell: &Shell,
    request: ThemeSynthesisRequest,
    estimate_only: bool,
    allow_send: bool,
    out: Out,
) -> Result<Code, CliError> {
    let estimate = shell.engine.estimate_theme_synthesis(&request)?;
    estimated(&estimate, "quotations", out);
    if estimate_only {
        return Ok(Code::Done);
    }
    may_send(
        shell,
        request.project_id,
        &request.provider,
        "the theme's quotations",
        allow_send,
        out,
    )?;
    let result = wait(shell.engine.synthesise_theme(request))?;
    for sentence in &result.sentences {
        out.note(&sentence.text);
    }
    match result.outcome {
        AnswerOutcome::Answered => {}
        AnswerOutcome::ModelSaidNo => {
            out.note(
                "The model said that these quotations do not allow a synthesis of this theme.",
            );
        }
        AnswerOutcome::NoneChecked => out.note(
            "The model wrote a synthesis, but none of its quotations stands word for word in the \
             passages, so none of it is shown.",
        ),
    }
    if !result.unchecked.is_empty() {
        out.note(format!(
            "{} sentence(s) left out: none of their quotations was found in the passages",
            result.unchecked.len()
        ));
    }
    out.say(
        format!(
            "Synthesis of “{}”: {} sentence(s) checked, cost {}{}",
            result.theme,
            result.sentences.len(),
            usd(result.cost_usd),
            if result.cached {
                " (already written)"
            } else {
                ""
            }
        ),
        json!({ "event": "theme_synthesis", "synthesis": result }),
    );
    Ok(Code::Done)
}

/// The next interview's brief: its estimate, then, unless `estimate_only`, the call once it
/// may be sent.
pub(crate) fn brief(
    shell: &Shell,
    request: NextInterviewRequest,
    estimate_only: bool,
    allow_send: bool,
    out: Out,
) -> Result<Code, CliError> {
    let estimate = shell.engine.estimate_next_interview(&request)?;
    estimated(&estimate, "themes and leads", out);
    if estimate_only {
        return Ok(Code::Done);
    }
    may_send(
        shell,
        request.project_id,
        &request.provider,
        "the project's themes and your leads",
        allow_send,
        out,
    )?;
    let brief = wait(shell.engine.next_interview_brief(request))?;
    out.note(&brief.summary);
    for (heading, items) in [
        ("Well covered", &brief.well_covered),
        ("Under-explored", &brief.under_explored),
        ("Follow-up probes", &brief.follow_up_probes),
        ("Emergent leads", &brief.emergent_leads),
    ] {
        if !items.is_empty() {
            out.note(format!("{heading}:"));
            for item in items {
                out.note(format!("  - {item}"));
            }
        }
    }
    out.say(
        format!(
            "Brief for the next interview written, cost {}{}",
            usd(brief.cost_usd),
            if brief.cached {
                " (already written)"
            } else {
                ""
            }
        ),
        json!({ "event": "next_interview_brief", "brief": brief }),
    );
    Ok(Code::Done)
}
