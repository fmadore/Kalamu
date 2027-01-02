//! Register check exceptions export (#678): delegates to `kalamu_core::records::checks` so the
//! companion `.exceptions.csv`/`.xlsx` table, JSON export, desktop command and CLI stay identical.

use kalamu_core::records::checks::{exceptions_json, exceptions_json_value, exceptions_table};
use kalamu_core::{ExportError, RegisterCheckReport, Table};
use serde_json::Value;

pub fn table(report: &RegisterCheckReport) -> Table {
    exceptions_table(report)
}

pub fn json_value(report: &RegisterCheckReport) -> Value {
    exceptions_json_value(report)
}

pub fn json_string(report: &RegisterCheckReport) -> Result<String, ExportError> {
    exceptions_json(report).map_err(|e| ExportError::Write {
        format: "JSON",
        message: e.to_string(),
    })
}
