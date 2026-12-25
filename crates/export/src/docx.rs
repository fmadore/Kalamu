use docx_rs::{BreakType, Docx, Run};
use kalamu_core::direction::right_to_left;
use kalamu_core::{ExportDocument, ExportError, ExportFormat, Exporter, Task};

use crate::emphasis::{Emphasis, emphasised};
use crate::word::{add, pack, paragraph, runs, said};

/// A Word document: title, a line naming the model, then each page under a small heading.
/// Line breaks inside paragraphs are kept, since diplomatic transcriptions rely on them. Words a
/// model wrote between Markdown's emphasis marks are set in italics or bold, their marks left
/// out, as the review shows them. A paragraph written right to left is marked so
/// ([`crate::word`]).
pub struct DocxExporter;

impl Exporter for DocxExporter {
    fn format(&self) -> ExportFormat {
        ExportFormat::Docx
    }

    fn supports(&self, _task: Task) -> bool {
        true
    }

    fn export(&self, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        let heading = |run: Run| run.bold().size(24);
        let mut docx = Docx::new()
            .add_paragraph(said(&doc.source.file_name, |run| run.bold().size(32)))
            .add_paragraph(said(
                &format!(
                    "{} · {} · prompt: {}",
                    doc.provenance.read_by(),
                    doc.setup.model,
                    doc.setup.prompt.preset_name
                ),
                |run| run.italic().size(18).color("666666"),
            ));
        if doc.task == Task::Contents {
            let fields = crate::contents::fields(doc);
            for entry in crate::contents::list(doc) {
                docx = docx.add_paragraph(said(
                    &crate::contents::value(entry, kalamu_core::contents::TITLE),
                    heading,
                ));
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
                    let label = format!("{label}: ");
                    let pieces = [(label.as_str(), true), (value.as_str(), false)];
                    let set = |run: Run, bold| if bold { run.bold() } else { run };
                    docx = docx.add_paragraph(add(paragraph(false), runs(&pieces, false, set)));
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
                docx = docx.add_paragraph(said(&marker, heading));
            }
            for block in crate::part_text(doc, i).split("\n\n") {
                let turned = right_to_left(block);
                let mut paragraph = paragraph(turned);
                for (n, line) in block.lines().enumerate() {
                    if n > 0 {
                        paragraph =
                            paragraph.add_run(Run::new().add_break(BreakType::TextWrapping));
                    }
                    let pieces: Vec<(&str, Emphasis)> = emphasised(line)
                        .into_iter()
                        .filter(|s| s.kind != Emphasis::Mark)
                        .map(|s| (s.text, s.kind))
                        .collect();
                    paragraph = add(
                        paragraph,
                        runs(&pieces, turned, |run, kind| match kind {
                            Emphasis::Italic => run.italic(),
                            Emphasis::Bold => run.bold(),
                            Emphasis::Plain | Emphasis::Mark => run,
                        }),
                    );
                }
                docx = docx.add_paragraph(paragraph);
            }
        }
        pack(docx)
    }
}
