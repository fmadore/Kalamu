//! A report written as a Word document, to read or print.

use std::io::Cursor;

use docx_rs::{Docx, Paragraph, Run};
use kalamu_core::ExportError;
use kalamu_core::report::Report;

fn said(text: &str) -> Run {
    // XML forbids some characters, which docx-rs writes as they are.
    let text: String = text
        .chars()
        .filter(|c| crate::layout::xml_allows(*c))
        .collect();
    Run::new().add_text(text)
}

pub fn report_docx(report: &Report) -> Result<Vec<u8>, ExportError> {
    let mut docx =
        Docx::new().add_paragraph(Paragraph::new().add_run(said(&report.title).bold().size(32)));
    for line in &report.intro {
        docx = docx.add_paragraph(Paragraph::new().add_run(said(line)));
    }
    for section in &report.sections {
        docx = docx.add_paragraph(
            Paragraph::new()
                .keep_next(true)
                .add_run(said(&section.heading).bold().size(24)),
        );
        for line in &section.lines {
            let mut paragraph =
                Paragraph::new().add_run(said(&format!("{}: ", line.label)).color("666666"));
            for (i, words) in line.words.iter().enumerate() {
                if i > 0 {
                    paragraph = paragraph.add_run(said(" "));
                }
                let run = said(&words.text);
                paragraph = paragraph.add_run(if words.differ {
                    run.bold().underline("single")
                } else {
                    run
                });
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
