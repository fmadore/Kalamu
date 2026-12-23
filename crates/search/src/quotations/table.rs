//! Checked quotations as a table, and a passage's place in words.

use kalamu_core::{CsvCells, Table};

use super::{PageCheck, QuotationReport, QuotedPassage, Verdict};
use crate::concordance::place;

impl QuotationReport {
    /// The report as a table, a row for each quotation.
    pub fn table(&self) -> Table {
        let headings = [
            "number",
            "where",
            "quotation",
            "cited",
            "verdict",
            "document",
            "date",
            "place",
            "source_text",
            "words_differing",
            "page",
            "quoted_there",
            "reviewed",
            "also_in",
        ];
        let rows = self
            .quotations
            .iter()
            .map(|q| {
                let place = match &q.note {
                    Some(n) if n.endnote => format!("endnote {}", n.number),
                    Some(n) => format!("footnote {}", n.number),
                    None => format!("paragraph {}", q.paragraph),
                };
                let mut row = vec![
                    q.number.to_string(),
                    place,
                    q.text.clone(),
                    q.cited.clone().unwrap_or_default(),
                    match q.verdict {
                        Verdict::Exact => "exact",
                        Verdict::Close => "close",
                        Verdict::Differs => "differs",
                        Verdict::NotFound => "not found",
                    }
                    .to_string(),
                ];
                let Some(f) = &q.found else {
                    row.resize(headings.len(), String::new());
                    return row;
                };
                let yes = |b: bool| if b { "yes" } else { "no" }.to_string();
                let source: Vec<&str> = f
                    .stretches
                    .iter()
                    .map(|s| s.source.as_str())
                    .filter(|s| !s.is_empty())
                    .collect();
                row.extend([
                    f.title.clone(),
                    f.date.clone().unwrap_or_default(),
                    f.place(),
                    source.join(" "),
                    f.differing.to_string(),
                    match f.page {
                        Some(PageCheck::Agrees) => "agrees",
                        Some(PageCheck::Shifted) => "agrees, numbered otherwise",
                        Some(PageCheck::Differs) => "differs",
                        Some(PageCheck::Unsure) => "to check",
                        None => "",
                    }
                    .to_string(),
                    yes(f.quoted_there),
                    yes(f.reviewed),
                    q.others
                        .iter()
                        .map(|o| o.title.as_str())
                        .collect::<Vec<_>>()
                        .join("; "),
                ]);
                row
            })
            .collect();
        Table {
            headings: headings.map(String::from).to_vec(),
            rows,
            cells: CsvCells::Guarded,
        }
    }
}

impl QuotedPassage {
    /// Its page, or its time in a recording.
    pub fn place(&self) -> String {
        place(self.at_ms, &self.piece, self.index)
    }
}
