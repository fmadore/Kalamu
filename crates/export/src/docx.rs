use std::io::Cursor;

use crate::emphasis::{Emphasis, emphasised};
use docx_rs::{BreakType, Docx, Paragraph, Run};
use kalamu_core::{ExportDocument, ExportError, ExportFormat, Exporter, Task};

/// A Word document: title, a line naming the model, then each page under a small heading.
/// Line breaks inside paragraphs are kept, since diplomatic transcriptions rely on them. Words a
/// model wrote between Markdown's emphasis marks are set in italics or bold, their marks left
/// out, as the review shows them.
pub struct DocxExporter;

/// `text` without the characters XML forbids, which docx-rs writes as they are: Word refuses the
/// whole file for one of them.
fn allowed(text: impl AsRef<str>) -> String {
    text.as_ref()
        .chars()
        .filter(|c| crate::layout::xml_allows(*c))
        .collect()
}

/// A stretch of text on its own.
fn said(text: impl AsRef<str>) -> Run {
    Run::new().add_text(allowed(text))
}

impl Exporter for DocxExporter {
    fn format(&self) -> ExportFormat {
        ExportFormat::Docx
    }

    fn supports(&self, _task: Task) -> bool {
        true
    }

    fn export(&self, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        let mut docx = Docx::new()
            .add_paragraph(Paragraph::new().add_run(said(&doc.source.file_name).bold().size(32)))
            .add_paragraph(
                Paragraph::new().add_run(
                    said(format!(
                        "{} · {} · prompt: {}",
                        doc.setup.provider, doc.setup.model, doc.setup.prompt.preset_name
                    ))
                    .italic()
                    .size(18)
                    .color("666666"),
                ),
            );
        if doc.task == Task::Contents {
            let fields = crate::contents::fields(doc);
            for entry in crate::contents::list(doc) {
                docx = docx.add_paragraph(
                    Paragraph::new().add_run(
                        said(crate::contents::value(entry, kalamu_core::contents::TITLE))
                            .bold()
                            .size(24),
                    ),
                );
                let pages = crate::contents::value(entry, kalamu_core::contents::PAGES);
                let mut lines: Vec<(String, String)> = Vec::new();
                if !pages.is_empty() {
                    lines.push(("Pages".into(), pages));
                }
                lines.extend(
                    crate::contents::details(&fields, entry)
                        .into_iter()
                        .map(|(l, v)| (l.to_string(), v)),
                );
                for (label, value) in lines {
                    docx = docx.add_paragraph(
                        Paragraph::new()
                            .add_run(said(format!("{label}: ")).bold())
                            .add_run(said(value)),
                    );
                }
            }
        }
        let parts = if doc.task == Task::Contents {
            0
        } else {
            doc.parts.len()
        };
        for i in 0..parts {
            if let Some(marker) = crate::marker(doc, i) {
                docx = docx.add_paragraph(Paragraph::new().add_run(said(marker).bold().size(24)));
            }
            for block in crate::part_text(doc, i).split("\n\n") {
                let mut paragraph = Paragraph::new();
                for (n, line) in block.lines().enumerate() {
                    let mut stretches = emphasised(line)
                        .into_iter()
                        .filter(|s| s.kind != Emphasis::Mark)
                        .peekable();
                    // An empty line still takes its break.
                    if n > 0 && stretches.peek().is_none() {
                        paragraph =
                            paragraph.add_run(Run::new().add_break(BreakType::TextWrapping));
                    }
                    for (m, stretch) in stretches.enumerate() {
                        let mut run = Run::new();
                        if n > 0 && m == 0 {
                            run = run.add_break(BreakType::TextWrapping);
                        }
                        run = run.add_text(allowed(stretch.text));
                        paragraph = paragraph.add_run(match stretch.kind {
                            Emphasis::Italic => run.italic(),
                            Emphasis::Bold => run.bold(),
                            Emphasis::Plain | Emphasis::Mark => run,
                        });
                    }
                }
                docx = docx.add_paragraph(paragraph);
            }
        }
        let mut out = Cursor::new(Vec::new());
        docx.build()
            .pack(&mut out)
            .map_err(|e| ExportError::Write {
                format: "Word",
                message: e.to_string(),
            })?;
        Ok(out.into_inner())
    }
}
