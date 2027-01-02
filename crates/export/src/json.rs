use kalamu_core::{ExportDocument, ExportError, ExportFormat, Exporter, Task};
use serde_json::json;

/// Everything, machine-readable: source, set-up, each part with its corrections and segments,
/// and the provenance record. The schema is documented in `docs/formats.md`.
pub struct JsonExporter;

pub const SCHEMA: &str = "kalamu-result";
pub const SCHEMA_VERSION: u32 = 1;

impl Exporter for JsonExporter {
    fn format(&self) -> ExportFormat {
        ExportFormat::Json
    }

    fn supports(&self, _task: Task) -> bool {
        true
    }

    fn export(&self, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        let records = crate::records::columns(doc).is_some();
        let parts: Vec<_> = doc
            .parts
            .iter()
            .map(|p| {
                let mut part = json!({
                    "piece": p.piece,
                    "label": p.piece.label(),
                    "text": p.text,
                    "segments": p.segments,
                    "corrected": p.corrected,
                    "reviewed": p.reviewed,
                });
                // A page's label typed by the researcher (#52), beside its number.
                if let Some(label) = doc.source.page_label(&p.piece) {
                    part["page_label"] = json!(label);
                }
                // A piece that could not be read: its place kept, with the reason.
                if let Some(reason) = &p.failed {
                    part["failed"] = json!(reason);
                }
                // A quick decision's answers, as probabilities; other documents keep their shape.
                if !p.decisions.is_empty() {
                    part["decisions"] = json!(p.decisions);
                }
                // Only analyses have fields: their answers by key, and the reasons given. Other
                // documents keep their version 1 shape.
                // A table of contents' entries, each an object of its fields' values.
                if doc.task == Task::Contents {
                    let entries: Vec<serde_json::Value> = kalamu_core::contents::entries(&p.fields)
                        .iter()
                        .map(|entry| {
                            json!(
                                entry
                                    .iter()
                                    .map(|a| (a.key.clone(), json!(a.value)))
                                    .collect::<serde_json::Map<_, _>>()
                            )
                        })
                        .collect();
                    part["entries"] = json!(entries);
                } else if records {
                    // Records: the rows are listed once, below, each with its page.
                } else if !p.fields.is_empty() {
                    let fields: serde_json::Map<_, _> = p
                        .fields
                        .iter()
                        .map(|a| (a.key.clone(), json!(a.value)))
                        .collect();
                    part["fields"] = json!(fields);
                    let reasons: serde_json::Map<_, _> = p
                        .fields
                        .iter()
                        .filter_map(|a| Some((a.key.clone(), json!(a.reason.as_ref()?))))
                        .collect();
                    if !reasons.is_empty() {
                        part["reasons"] = json!(reasons);
                    }
                }
                part
            })
            .collect();
        // No model read an imported transcript or placed XML extraction.
        let by_model = doc.provenance.imported.is_none() && doc.provenance.imported_ocr.is_none();
        let mut value = json!({
            "schema": SCHEMA,
            "schema_version": SCHEMA_VERSION,
            "task": doc.task,
            "source": {
                "file_name": doc.source.file_name,
                "sha256": doc.source.sha256,
                "size_bytes": doc.source.size_bytes,
            },
            "setup": {
                "label": doc.setup.label,
                "provider": by_model.then_some(&doc.setup.provider),
                "model": by_model.then_some(&doc.setup.model),
                "prompt": by_model.then_some(&doc.setup.prompt.preset_name),
            },
            "parts": parts,
            "provenance": doc.provenance,
        });
        // An analysis that cites the text: the text its quotations' anchors count in, and the
        // rows of the tables written beside its own.
        if let Some(fields) = crate::cited::fields(doc) {
            let (quotations, exceptions) = crate::cited::evidence::json(doc, fields);
            value["snapshot"] = crate::cited::snapshot(doc);
            value["quotations"] = json!(quotations);
            value["exceptions"] = json!(exceptions);
        }
        // Records: one object per entry, with its file, page and place on the page.
        if records {
            value["rows"] = json!(crate::records::json_rows(doc));
            if let Some(columns) = crate::records::columns(doc) {
                let joined = crate::records::joined::json_entries(doc, columns);
                if !joined.is_empty() {
                    value["joined"] = json!(joined);
                }
            }
            if let Some(report) = &doc.register_checks {
                value["register_checks"] = crate::records::exceptions::json_value(report);
            }
        }
        // A bibliography: beside its rows as each page has them, its references.
        if let Some(read) = &doc.references {
            value["references"] = json!(crate::references::json(read));
        }
        serde_json::to_vec_pretty(&value).map_err(|e| ExportError::Write {
            format: "JSON",
            message: e.to_string(),
        })
    }
}
