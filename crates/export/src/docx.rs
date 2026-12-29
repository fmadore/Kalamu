use docx_rs::{BreakType, Docx, Paragraph, Run};
use kalamu_core::direction::right_to_left;
use kalamu_core::{ExportDocument, ExportError, ExportFormat, Exporter, Task};

use crate::emphasis::{Emphasis, emphasised};
use crate::html_table::{Stretch, stretches};
use crate::word::{add, pack, paragraph, runs, said};

mod table;

/// A Word document: title, a line naming the model, then each page under a small heading.
/// Line breaks inside paragraphs are kept, since diplomatic transcriptions rely on them. Words a
/// model wrote between Markdown's emphasis marks are set in italics or bold, their marks left
/// out, as the review shows them; a table a model wrote in HTML is a table. A paragraph written
/// right to left is marked so ([`crate::word`]).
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
        let references = crate::references::list(doc);
        let parts = if doc.task == Task::Contents || references.is_some() {
            0
        } else {
            doc.parts.len()
        };
        for reference in references.iter().flatten() {
            docx = docx.add_paragraph(said(reference, |run| run));
        }
        for i in 0..parts {
            if let Some(marker) = crate::marker(doc, i) {
                docx = docx.add_paragraph(said(&marker, heading));
            }
            let text = crate::part_text(doc, i);
            let stretches = stretches(&text);
            for stretch in &stretches {
                let words = match stretch {
                    Stretch::Table(read) => {
                        docx = table::add(docx, read);
                        continue;
                    }
                    // The line breaks beside a table only set it apart.
                    Stretch::Words(words) if stretches.len() > 1 => words.trim(),
                    Stretch::Words(words) => words,
                };
                if words.is_empty() && stretches.len() > 1 {
                    continue;
                }
                let words = words.replace("\r\n", "\n");
                for block in words.split("\n\n") {
                    docx = docx.add_paragraph(set(block, right_to_left(block), |run| run));
                }
            }
        }
        pack(docx)
    }
}

/// `block` as a paragraph, its lines and its emphasis kept, each run set by `how` first.
fn set(block: &str, turned: bool, how: impl Fn(Run) -> Run) -> Paragraph {
    let mut paragraph = paragraph(turned);
    for (n, line) in block.lines().enumerate() {
        if n > 0 {
            paragraph = paragraph.add_run(Run::new().add_break(BreakType::TextWrapping));
        }
        let pieces: Vec<(&str, Emphasis)> = emphasised(line)
            .into_iter()
            .filter(|s| s.kind != Emphasis::Mark)
            .map(|s| (s.text, s.kind))
            .collect();
        let emphasis = |run: Run, kind| match kind {
            Emphasis::Italic => how(run).italic(),
            Emphasis::Bold => how(run).bold(),
            Emphasis::Plain | Emphasis::Mark => how(run),
        };
        paragraph = add(paragraph, runs(&pieces, turned, emphasis));
    }
    paragraph
}
