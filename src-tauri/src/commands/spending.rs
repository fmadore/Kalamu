//! What the researcher spends (#281): a job's ceiling, set at Start and when a job its ceiling
//! paused is resumed; and Settings › Spending's report and its export, read from the ledger in
//! the job database.

use kalamu_core::{JobId, SpendingReport};
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};

/// Sets the ceiling a job stops at, or takes it away with `None`; taken at the job's next start.
#[tauri::command]
pub async fn set_job_ceiling(
    app: tauri::AppHandle,
    id: JobId,
    ceiling_usd: Option<f64>,
) -> CmdResult<()> {
    super::with_state(app, move |state| {
        Ok(state.engine.set_job_ceiling(id, ceiling_usd)?)
    })
    .await
}

/// The ceiling a job stops at, once it has one.
#[tauri::command]
pub async fn job_ceiling(app: tauri::AppHandle, id: JobId) -> CmdResult<Option<f64>> {
    super::with_state(app, move |state| Ok(state.engine.job_ceiling(id)?)).await
}

/// The ledger added up by month, provider, model and project, for one year or every year.
#[tauri::command]
pub async fn spending_report(
    state: State<'_, AppState>,
    year: Option<i32>,
) -> CmdResult<SpendingReport> {
    let store = state.result_cache.clone();
    let apart = state.engine.engines_inside();
    let here = state.engine.on_this_computer();
    super::off_thread(move || {
        store
            .spending_report(year, &apart, &here)
            .map_err(|e| AppError::new(id::INTERNAL, e))
    })
    .await
}

/// The ledger's lines of one year or every year, as a workbook at `path` and as CSV beside it.
/// Returns the CSV's path when it was written under another name than the workbook's
/// ([`super::write_table`]).
#[tauri::command]
pub async fn export_spending(
    state: State<'_, AppState>,
    year: Option<i32>,
    path: String,
) -> CmdResult<Vec<String>> {
    let store = state.result_cache.clone();
    let ledger = state.exports.clone();
    let apart = state.engine.engines_inside();
    super::off_thread(move || {
        let entries = store
            .spending_entries(year, &apart)
            .map_err(|e| AppError::new(id::INTERNAL, e))?;
        write_spending(
            std::path::Path::new(&path),
            &kalamu_core::spending_table(&entries),
            &ledger,
        )
    })
    .await
}

fn write_spending(
    path: &std::path::Path,
    table: &kalamu_core::Table,
    ledger: &crate::exports::ExportLedger,
) -> CmdResult<Vec<String>> {
    super::write_table(
        path,
        super::Asked::Workbook,
        table,
        |m| AppError::new(id::FILE, m),
        ledger,
    )
}

#[cfg(test)]
mod tests {
    use super::super::table_export_tests;

    #[test]
    fn the_spending_export_keeps_the_researchers_files() {
        table_export_tests::keeps_the_researchers_files(
            "Spending 2026.xlsx",
            &["csv"],
            &|path, ledger| super::write_spending(path, &table_export_tests::table(), ledger),
        );
        table_export_tests::replaces_its_own_files(
            "Spending 2026.xlsx",
            &["csv"],
            &|path, ledger| super::write_spending(path, &table_export_tests::table(), ledger),
        );
    }
}
