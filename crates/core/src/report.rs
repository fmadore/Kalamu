//! A report to print: headed sections of labelled lines, with words marked as changed. What a
//! check found, handed to the exporter that writes it as a document.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    pub title: String,
    pub intro: Vec<String>,
    pub sections: Vec<ReportSection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReportSection {
    pub heading: String,
    pub lines: Vec<ReportLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReportLine {
    pub label: String,
    pub words: Vec<ReportWords>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportWords {
    pub text: String,
    /// They differ from what they are set against: written in bold and underlined, so that they
    /// stand out in print without colour.
    pub differ: bool,
}

impl ReportLine {
    pub fn plain(label: &str, text: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            words: vec![ReportWords {
                text: text.into(),
                differ: false,
            }],
        }
    }
}
