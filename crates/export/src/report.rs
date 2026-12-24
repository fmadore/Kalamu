//! A report written as a Word document, to read or print.

use docx_rs::{Docx, Run};
use kalamu_core::ExportError;
use kalamu_core::report::Report;

use crate::word::{add, pack, paragraph, runs, said};

/// How a line's words are set.
#[derive(Clone, Copy)]
enum Set {
    Label,
    Words,
    /// Words that differ from what they are compared with.
    Differ,
}

pub fn report_docx(report: &Report) -> Result<Vec<u8>, ExportError> {
    let mut docx = Docx::new().add_paragraph(said(&report.title, |run| run.bold().size(32)));
    for line in &report.intro {
        docx = docx.add_paragraph(said(line, |run| run));
    }
    for section in &report.sections {
        docx =
            docx.add_paragraph(said(&section.heading, |run| run.bold().size(24)).keep_next(true));
        for line in &section.lines {
            let label = format!("{}: ", line.label);
            let mut pieces = vec![(label.as_str(), Set::Label)];
            for (i, words) in line.words.iter().enumerate() {
                if i > 0 {
                    pieces.push((" ", Set::Words));
                }
                let set = if words.differ {
                    Set::Differ
                } else {
                    Set::Words
                };
                pieces.push((words.text.as_str(), set));
            }
            docx = docx.add_paragraph(add(
                paragraph(false),
                runs(&pieces, false, |run: Run, set| match set {
                    Set::Label => run.color("666666"),
                    Set::Words => run,
                    Set::Differ => run.bold().underline("single"),
                }),
            ));
        }
    }
    pack(docx)
}
