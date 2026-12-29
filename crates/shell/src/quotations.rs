//! A draft's quotations checked against a project (#478), as both shells do it: the draft, a
//! Word or LibreOffice file, read by `kalamu-media`, checked by `kalamu-search`, and what was
//! found written as a table and as a report to print. Nothing is sent, and the draft is only
//! read.

use std::path::{Path, PathBuf};

use kalamu_core::ProjectId;
use kalamu_core::report::{Report, ReportLine, ReportSection, ReportWords};
use kalamu_media::MediaError;
use kalamu_search::{
    CheckedQuotation, PageCheck, QuotationReport, Search, SearchError, TextScope, Verdict,
};

use crate::exports::{Asked, ExportLedger, TableNotWritten, write_table, write_whole};

/// Why a draft was not checked.
#[derive(Debug)]
pub enum NotChecked {
    Draft(MediaError),
    Search(SearchError),
}

/// Checks the quotations of the draft at `path`.
pub fn check_draft(
    search: &Search,
    project: ProjectId,
    path: &Path,
    scope: &TextScope,
    stop: &dyn Fn() -> bool,
    progress: &dyn Fn(u32, u32),
) -> Result<QuotationReport, NotChecked> {
    let draft = kalamu_media::read_draft(path).map_err(NotChecked::Draft)?;
    search
        .check_draft(project, &draft, scope, stop, progress)
        .map_err(NotChecked::Search)
}

/// Writes what was found: the workbook at `path`, the same table as CSV and the report to print
/// (`.docx`) beside it. As [`write_table`], it replaces no file an export did not write.
pub fn write(
    path: &Path,
    report: &QuotationReport,
    ledger: &ExportLedger,
) -> Result<Vec<(PathBuf, bool)>, TableNotWritten> {
    let printed = kalamu_export::report_docx(&printable(report))
        .map_err(|e| TableNotWritten::Made(e.to_string()))?;
    let mut written = write_table(path, Asked::Workbook, &report.table(), ledger)?;
    let chosen = path.with_extension("xlsx");
    let name = kalamu_prompts::beside(&chosen, &["docx"], |p| ledger.wrote(p))
        .and_then(|names| names.into_iter().next())
        .ok_or_else(|| TableNotWritten::NoName(chosen.clone()))?;
    write_whole(&name, &printed).map_err(TableNotWritten::File)?;
    ledger.record(&name, &printed);
    let renamed = name != chosen.with_extension("docx");
    written.push((name, renamed));
    Ok(written)
}

fn printable(report: &QuotationReport) -> Report {
    let c = &report.coverage;
    let mut intro = vec![
        format!(
            "{} quotations: {} exact, {} close, {} differ, {} not found.",
            report.quotations.len(),
            report.exact,
            report.close,
            report.differs,
            report.not_found
        ),
        format!(
            "Looked for in the text of {} of {} documents. A quotation not found may come from a \
             work outside the project, or from a page not read or misread.",
            c.read, c.documents
        ),
    ];
    if !c.undecided.is_empty() {
        intro.push(format!(
            "{} documents were left out: each has several readings and none preferred.",
            c.undecided.len()
        ));
    }
    Report {
        title: "Quotations checked".into(),
        intro,
        sections: report.quotations.iter().map(section).collect(),
    }
}

fn section(q: &CheckedQuotation) -> ReportSection {
    let place = match q.note {
        Some(n) if n.endnote => format!("endnote {}", n.number),
        Some(n) => format!("footnote {}", n.number),
        None => format!("paragraph {}", q.paragraph),
    };
    let verdict = match q.verdict {
        Verdict::Exact => "Exact",
        Verdict::Close => "Close",
        Verdict::Differs => "Differs",
        Verdict::NotFound => "Not found",
    };
    let mut out = ReportSection {
        heading: format!("{}. {verdict} ({place})", q.number),
        lines: Vec::new(),
    };
    let Some(f) = &q.found else {
        out.lines.push(ReportLine::plain("Draft", &q.text));
        if let Some(cited) = &q.cited {
            out.lines.push(ReportLine::plain("Cited", cited));
        }
        return out;
    };
    let side = |label: &str, text: fn(&kalamu_search::Stretch) -> &String| ReportLine {
        label: label.into(),
        words: f
            .stretches
            .iter()
            .filter(|s| !text(s).is_empty())
            .map(|s| ReportWords {
                text: text(s).clone(),
                differ: !s.same,
            })
            .collect(),
    };
    out.lines.push(side("Draft", |s| &s.draft));
    if q.verdict != Verdict::Exact {
        out.lines.push(side("Source", |s| &s.source));
    }
    let date = f
        .date
        .as_ref()
        .map_or_else(String::new, |d| format!(", {d}"));
    let place = f.place();
    let mut found = format!("{}{date}, {place}", f.title);
    if f.quoted_there {
        found.push_str(" (between quotation marks there too)");
    }
    out.lines.push(ReportLine::plain("Found in", found));
    if let Some(cited) = &q.cited {
        let page = match f.page {
            Some(PageCheck::Agrees) => " (the page agrees)",
            Some(PageCheck::Shifted) => {
                " (the page agrees: this document's pages are numbered otherwise than its file)"
            }
            Some(PageCheck::Differs) => " (another page than the one found)",
            Some(PageCheck::Unsure) => " (the page numbers differ: to check)",
            None => "",
        };
        out.lines
            .push(ReportLine::plain("Cited", format!("{cited}{page}")));
    }
    if !q.others.is_empty() {
        let titles: Vec<&str> = q.others.iter().map(|o| o.title.as_str()).collect();
        out.lines
            .push(ReportLine::plain("Also in", titles.join("; ")));
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use kalamu_search::TextCoverage;

    #[test]
    fn a_report_is_written_as_a_table_and_as_a_document() {
        let dir = tempfile::tempdir().unwrap();
        let ledger = ExportLedger::open(dir.path().join("ledger.json"));
        let report = QuotationReport {
            quotations: vec![CheckedQuotation {
                number: 1,
                text: "nul ne sait ce que le vent emporta".into(),
                paragraph: 4,
                note: None,
                cited: Some("Kaba 1974, 12".into()),
                verdict: Verdict::NotFound,
                found: None,
                others: Vec::new(),
            }],
            exact: 0,
            close: 0,
            differs: 0,
            not_found: 1,
            coverage: TextCoverage::default(),
        };
        // A file of the researcher's keeps its name.
        std::fs::write(dir.path().join("check.docx"), "mine").unwrap();
        let written = write(&dir.path().join("check.xlsx"), &report, &ledger).unwrap();
        let names: Vec<String> = written
            .iter()
            .map(|(p, _)| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["check.xlsx", "check.csv", "check (2).docx"]);
        assert_eq!(
            std::fs::read_to_string(dir.path().join("check.docx")).unwrap(),
            "mine"
        );
        let text = kalamu_media::TextSource::open(&written[2].0)
            .unwrap()
            .text()
            .unwrap();
        assert!(text.contains("1. Not found (paragraph 4)"));
        assert!(text.contains("Draft: nul ne sait"));
    }
}
