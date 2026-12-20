//! What the researcher's work cost (`spending`, `spending export`): Settings › Spending's report,
//! read from the ledger in the job database as the app reads it, and its export, the ledger's
//! lines as a workbook and a CSV beside it, written by the code the app's export writes with
//! (`kalamu_shell::exports`), so the files are the same and an export never replaces a file of the
//! researcher's. Nothing is sent.

use std::path::{Path, PathBuf};

use clap::Subcommand;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::{Out, usd};
use crate::shell::Shell;
use kalamu_shell::exports::{Asked, ExportLedger, TableNotWritten, write_table};

#[derive(Subcommand)]
pub enum SpendingAction {
    /// Write the ledger's lines as a workbook (.xlsx) and a CSV beside it.
    Export {
        /// The workbook to write; "Kalamu spending.xlsx" (with the year) in the current folder
        /// by default.
        #[arg(value_name = "FILE")]
        file: Option<PathBuf>,
        /// Only this year's lines.
        #[arg(long)]
        year: Option<i32>,
        /// Replace the workbook when one is already there.
        #[arg(long)]
        replace: bool,
    },
}

/// `spending`, or `spending export`.
pub fn dispatch(
    shell: &Shell,
    action: Option<SpendingAction>,
    year: Option<i32>,
    out: Out,
) -> Result<Code, CliError> {
    match action {
        None => report(shell, year, out),
        Some(SpendingAction::Export {
            file,
            year: y,
            replace,
        }) => export(shell, file, y.or(year), replace, out),
    }
}

/// The ledger added up by month, provider, model and project, as Settings › Spending shows it.
fn report(shell: &Shell, year: Option<i32>, out: Out) -> Result<Code, CliError> {
    let engine = &shell.engine;
    let report =
        shell
            .store
            .spending_report(year, &engine.engines_inside(), &engine.on_this_computer())?;
    let mut total = 0.0;
    for row in &report.rows {
        total += row.cost_usd;
        let calls = row.priced + row.unpriced + row.here;
        let mut apart = Vec::new();
        if row.unpriced > 0 {
            apart.push(format!("{} without a price", row.unpriced));
        }
        if row.here > 0 {
            apart.push(format!("{} on this computer", row.here));
        }
        out.say(
            format!(
                "{}  {:<12} {:<32} {:<20} {:>10}  {} {}{}",
                row.month,
                row.provider.as_str(),
                row.model,
                row.project_name.as_deref().unwrap_or("–"),
                usd(Some(row.cost_usd)),
                calls,
                if calls == 1 { "call" } else { "calls" },
                if apart.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", apart.join(", "))
                }
            ),
            json!({ "event": "spending", "row": row }),
        );
    }
    out.say(
        format!(
            "{}: {} in all{}",
            year.map_or_else(|| "Every year".to_string(), |y| y.to_string()),
            usd(Some(total)),
            if report.rows.is_empty() {
                ", nothing recorded".to_string()
            } else {
                String::new()
            }
        ),
        json!({
            "event": "spending_total",
            "year": year,
            "cost_usd": total,
            "years": report.years,
            "since": report.since,
            "earlier": report.earlier,
        }),
    );
    if report.earlier {
        out.note(
            "Some lines were counted, when the record began, from what the job database held then.",
        );
    }
    Ok(Code::Done)
}

/// The ledger's lines written as Settings › Spending's export writes them.
fn export(
    shell: &Shell,
    file: Option<PathBuf>,
    year: Option<i32>,
    replace: bool,
    out: Out,
) -> Result<Code, CliError> {
    let file = crate::session::resolve(&file.unwrap_or_else(|| {
        PathBuf::from(match year {
            Some(y) => format!("Kalamu spending {y}.xlsx"),
            None => "Kalamu spending.xlsx".into(),
        })
    }));
    let workbook = file.with_extension("xlsx");
    if workbook.exists() && !replace {
        return Err(CliError::Usage(format!(
            "{} is already there: run again with --replace to replace it",
            workbook.display()
        )));
    }
    let entries = shell
        .store
        .spending_entries(year, &shell.engine.engines_inside())?;
    let ledger = ExportLedger::open(shell.data.join("exports.json"));
    let written = write(&file, &kalamu_core::spending_table(&entries), &ledger)?;
    for path in &written {
        out.say(
            format!("Wrote {}", path.display()),
            json!({ "event": "written", "path": path, "lines": entries.len() }),
        );
    }
    Ok(Code::Done)
}

fn write(
    file: &Path,
    table: &kalamu_core::Table,
    ledger: &ExportLedger,
) -> Result<Vec<PathBuf>, CliError> {
    write_table(file, Asked::Workbook, table, ledger)
        .map(|written| written.into_iter().map(|(path, _)| path).collect())
        .map_err(|e| {
            let why = match e {
                TableNotWritten::Made(m) => m,
                TableNotWritten::NoName(chosen) => {
                    format!("no free name is left beside {}", chosen.display())
                }
                TableNotWritten::File(e) => e.to_string(),
            };
            CliError::Other(format!("the spending could not be exported: {why}"))
        })
}
