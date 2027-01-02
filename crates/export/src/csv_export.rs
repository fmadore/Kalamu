use kalamu_core::result::clock;
use kalamu_core::{
    CsvCells, ExportDocument, ExportError, ExportFile, ExportFormat, Exporter, Table, Task,
};

use crate::html_table::in_lines;
use crate::timeline::said;
use crate::{table_csv, table_xlsx};

/// One row per page (text extraction), per segment (transcription), per document (analysis, a
/// quick decision) or per entry (records, a table of contents), as CSV for R, Python and other
/// tools. An analysis that reads bibliographies has a row per reference.
pub struct CsvExporter;

/// The same table as [`CsvExporter`]'s, as an Excel workbook, which opens by double-click in a
/// spreadsheet set to any language.
pub struct XlsxExporter;

impl Exporter for CsvExporter {
    fn format(&self) -> ExportFormat {
        ExportFormat::Csv
    }

    fn supports(&self, _task: Task) -> bool {
        true
    }

    fn export(&self, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        Ok(table_csv(&table(doc))?.into_bytes())
    }

    fn export_files(&self, doc: &ExportDocument) -> Result<Vec<ExportFile>, ExportError> {
        files(self, doc, |t| Ok(table_csv(t)?.into_bytes()))
    }
}

impl Exporter for XlsxExporter {
    fn format(&self) -> ExportFormat {
        ExportFormat::Xlsx
    }

    fn supports(&self, _task: Task) -> bool {
        true
    }

    fn export(&self, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        table_xlsx(&table(doc))
    }

    fn export_files(&self, doc: &ExportDocument) -> Result<Vec<ExportFile>, ExportError> {
        files(self, doc, table_xlsx)
    }
}

/// The table; beside it, for an analysis that cites the text, one row per quotation
/// (`<name>.quotations.csv`, `<name>.quotations.xlsx`) and, when there are any, the answers no
/// quotation shows (`<name>.exceptions.csv`); for records read with the page before, one row per
/// entry with those a page break cut joined (`<name>.joined.csv`). Each is written by `write`.
fn files(
    exporter: &dyn Exporter,
    doc: &ExportDocument,
    write: impl Fn(&Table) -> Result<Vec<u8>, ExportError>,
) -> Result<Vec<ExportFile>, ExportError> {
    let extension = exporter.format().extension();
    let mut files = vec![ExportFile::new(extension, write(&table(doc))?)];
    if let Some(fields) = crate::cited::fields(doc) {
        let quotations = crate::cited::evidence::passages(doc, fields);
        let suffix = format!("quotations.{extension}");
        files.push(ExportFile::new(suffix, write(&quotations)?));
        let exceptions = crate::cited::evidence::exceptions(doc, fields);
        let suffix = format!("exceptions.{extension}");
        files.push(ExportFile {
            only_over: exceptions.rows.is_empty(),
            ..ExportFile::new(suffix, write(&exceptions)?)
        });
    }
    if doc.setup.options.page_before
        && doc.references.is_none()
        && let Some(columns) = crate::records::columns(doc)
    {
        let joined = write(&crate::records::joined::table(doc, columns))?;
        files.push(ExportFile::new(format!("joined.{extension}"), joined));
    }
    if doc.references.is_none()
        && crate::cited::fields(doc).is_none()
        && crate::records::columns(doc).is_some()
        && let Some(report) = &doc.register_checks
    {
        let exceptions = crate::records::exceptions::table(report);
        files.push(ExportFile {
            only_over: exceptions.rows.is_empty(),
            ..ExportFile::new(format!("exceptions.{extension}"), write(&exceptions)?)
        });
    }
    Ok(files)
}

/// Every task's table is guarded in its CSV: the text was read off a document by a model (a list
/// item, a telephone number, a formula quoted, or one planted to run), the file is for a
/// spreadsheet, and the JSON export keeps the text exactly for a program. The workbook holds
/// every cell as text and needs no guarding.
fn table(doc: &ExportDocument) -> Table {
    // A bibliography: one row per reference, those a page break cut whole.
    if let (Some(read), Some(schema)) = (&doc.references, &doc.setup.prompt.schema) {
        return crate::references::table(std::slice::from_ref(read), schema);
    }
    // Records: one row per entry, however many pages.
    if let Some(columns) = crate::records::columns(doc) {
        return crate::records::table(doc, columns);
    }
    match doc.task {
        Task::TextExtraction | Task::TextCorrection | Task::Translation => {
            // The researcher's page labels (#52) in a column of their own beside the number,
            // which stays what a program joins on; absent when no page has one.
            let labels = doc.source.has_page_labels();
            let mut headings = strings(["page", "text", "corrected", "reviewed"]);
            if labels {
                headings.insert(1, "page_label".into());
            }
            Table {
                cells: CsvCells::Guarded,
                headings,
                rows: doc
                    .parts
                    .iter()
                    .enumerate()
                    .map(|(i, part)| {
                        let mut row = vec![
                            part.piece.label(),
                            // A spreadsheet shows no tab, and would run the cells of a table
                            // a model wrote together.
                            in_lines(&crate::part_text(doc, i), " | "),
                            part.corrected.to_string(),
                            part.reviewed.to_string(),
                        ];
                        if labels {
                            row.insert(1, doc.source.page_label(&part.piece).unwrap_or_default());
                        }
                        row
                    })
                    .collect(),
            }
        }
        // One row per document, one column per field (and per reason), labelled as the
        // researcher named them, so the file opens as a table in a spreadsheet.
        Task::Analysis => {
            let fields = doc
                .setup
                .prompt
                .schema
                .as_ref()
                .map(|s| s.fields.as_slice())
                .unwrap_or_default();
            let mut headings = vec!["file".to_string()];
            for field in fields {
                headings.push(field.label.clone());
                if field.reason {
                    headings.push(format!("{} (reason)", field.label));
                }
            }
            headings.extend(["corrected".into(), "reviewed".into()]);
            let rows = doc
                .parts
                .iter()
                .map(|part| {
                    let mut row = vec![doc.source.file_name.clone()];
                    for field in fields {
                        let answer = part.fields.iter().find(|a| a.key == field.key);
                        row.push(answer.map(|a| a.value.joined()).unwrap_or_default());
                        if field.reason {
                            row.push(answer.and_then(|a| a.reason.clone()).unwrap_or_default());
                        }
                    }
                    row.extend([part.corrected.to_string(), part.reviewed.to_string()]);
                    row
                })
                .collect();
            Table {
                headings,
                rows,
                cells: CsvCells::Guarded,
            }
        }
        // One row per entry: title, pages, then the researcher's fields.
        Task::Contents => {
            let fields = crate::contents::fields(doc);
            let mut headings = vec!["file".to_string()];
            headings.extend(fields.iter().map(|f| f.label.clone()));
            headings.extend(["corrected".into(), "reviewed".into()]);
            let part = doc
                .parts
                .iter()
                .find(|p| p.piece == kalamu_core::PieceRef::Whole);
            let (corrected, reviewed) = part.map_or((false, false), |p| (p.corrected, p.reviewed));
            let rows = crate::contents::list(doc)
                .iter()
                .map(|entry| {
                    let mut row = vec![doc.source.file_name.clone()];
                    row.extend(fields.iter().map(|f| crate::contents::value(entry, &f.key)));
                    row.extend([corrected.to_string(), reviewed.to_string()]);
                    row
                })
                .collect();
            Table {
                headings,
                rows,
                cells: CsvCells::Guarded,
            }
        }
        // One row for the file: each question's answer and its probabilities.
        Task::QuickDecision => crate::decisions::table(doc),
        Task::AudioTranscription => Table {
            cells: CsvCells::Guarded,
            headings: strings(["start", "end", "speaker", "text"]),
            rows: said(doc)
                .into_iter()
                .map(|line| {
                    let (start, end) = line.times.unzip();
                    let at = |ms: Option<u64>| ms.map(clock).unwrap_or_default();
                    let speaker = line.speaker.unwrap_or_default();
                    vec![at(start), at(end), speaker, line.text]
                })
                .collect(),
        },
    }
}

fn strings<const N: usize>(words: [&str; N]) -> Vec<String> {
    words.map(String::from).to_vec()
}
