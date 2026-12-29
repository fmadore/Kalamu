use kalamu_core::{ExportDocument, ExportError, ExportFormat, Exporter, Task};

use crate::html_table::in_lines;

/// Plain text, with `--- Page N ---` lines between pages as in zmo-ai-pipelines. A table a model
/// wrote in HTML is a line for each row, a tab between its cells, which a spreadsheet pastes into
/// its columns.
pub struct TextExporter;

impl Exporter for TextExporter {
    fn format(&self) -> ExportFormat {
        ExportFormat::Txt
    }

    fn supports(&self, _task: Task) -> bool {
        true
    }

    fn export(&self, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        if doc.task == Task::Contents {
            return Ok(crate::contents::text(doc).into_bytes());
        }
        if let Some(list) = crate::references::list(doc) {
            return Ok(format!("{}\n", list.join("\n\n")).into_bytes());
        }
        let mut out = String::new();
        for i in 0..doc.parts.len() {
            if let Some(marker) = crate::marker(doc, i) {
                if !out.is_empty() {
                    out.push_str("\n\n");
                }
                out.push_str(&format!("--- {marker} ---\n\n"));
            } else if !out.is_empty() {
                out.push_str("\n\n");
            }
            out.push_str(&in_lines(&crate::part_text(doc, i), "\t"));
        }
        out.push('\n');
        Ok(out.into_bytes())
    }
}
