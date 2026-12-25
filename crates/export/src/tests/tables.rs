//! The tables a model writes in HTML, in each file that sets them: tables in Word and TEI, lines
//! in the text file and the spreadsheets, and as they were written in Markdown and JSON.

use crate::tests::labels::docx_document_xml;

use super::*;

/// A register of schools: a caption, headings over several columns and rows, a cell on two
/// lines, a row left short, and the words around it.
const SCHOOLS: &str = "**Rapport** annuel :\n\n<table>\n<caption>Écoles ouvertes</caption>\n\
    <thead>\n<tr><th rowspan=\"2\">Cercle</th><th colspan=\"2\">Écoles &amp; médersas</th>\
    <th rowspan=\"2\">Observations</th></tr>\n<tr><th>1956</th><th>1957</th></tr>\n</thead>\n\
    <tbody>\n<tr><td>Kayes</td><td>12</td><td>14</td><td>dont deux<br>à *Yélimané*</td></tr>\n\
    <tr><td>Ségou</td><td>9</td><td>[illegible]</td></tr>\n</tbody>\n</table>\n\n\
    Bamako, 12 juin 1958.";

/// Two tables that touch, and nothing after the last.
const PRICES: &str = "<table><tr><td>Mil</td><td>45</td></tr></table>\n\
    <table><tr><td>Riz</td><td>60</td></tr></table>";

fn doc() -> ExportDocument {
    let mut doc = letter();
    doc.source.file_name = "rapport.pdf".into();
    doc.parts.truncate(2);
    doc.parts[0].text = SCHOOLS.into();
    doc.parts[1].text = PRICES.into();
    doc
}

fn text(format: ExportFormat, doc: &ExportDocument) -> String {
    String::from_utf8(run(format, doc)).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_table_matches_its_golden_files() {
    let doc = doc();
    check("tables.txt", &run(ExportFormat::Txt, &doc));
    check("tables.csv", &run(ExportFormat::Csv, &doc));
    check("tables.tei.xml", &run(ExportFormat::Tei, &doc));
    check_workbook("tables.xlsx.json", &run(ExportFormat::Xlsx, &doc));
}

#[test]
fn markdown_and_json_keep_a_table_as_the_model_wrote_it() {
    let doc = doc();
    assert!(text(ExportFormat::Markdown, &doc).contains(SCHOOLS));
    let json: serde_json::Value =
        serde_json::from_slice(&run(ExportFormat::Json, &doc)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(json["parts"][0]["text"], SCHOOLS);
}

/// The rows of a Word file's tables, each cell its words and the marks of what it covers.
fn rows(xml: &str) -> Vec<Vec<String>> {
    const MARKS: [(&str, &str); 4] = [
        ("<w:gridSpan w:val=\"2\"", " (two columns)"),
        ("<w:vMerge w:val=\"restart\"", " (goes down)"),
        ("<w:vMerge w:val=\"continue\"", " (from above)"),
        ("<w:b />", " (bold)"),
    ];
    let each = |text: &str, open: &str, close: &str| -> Vec<String> {
        let parts = text.split(open).skip(1);
        parts
            .filter_map(|p| p.split(close).next().map(String::from))
            .collect()
    };
    let cell = |cell: String| {
        let words = each(&cell, "<w:t xml:space=\"preserve\">", "</w:t>").join("/");
        let marks = MARKS.iter().filter(|(mark, _)| cell.contains(mark));
        words + &marks.map(|(_, said)| *said).collect::<String>()
    };
    let rows = each(xml, "<w:tr>", "</w:tr>").into_iter();
    rows.map(|row| {
        each(&row, "<w:tc>", "</w:tc>")
            .into_iter()
            .map(cell)
            .collect()
    })
    .collect()
}

#[test]
fn a_word_file_holds_a_table_with_its_merged_cells() {
    let xml = docx_document_xml(&run(ExportFormat::Docx, &doc()));
    assert_eq!(xml.matches("<w:tbl>").count(), 3);
    let rows = rows(&xml);
    assert_eq!(
        rows[..4],
        [
            vec![
                "Cercle (goes down) (bold)",
                "Écoles &amp; médersas (two columns) (bold)",
                "Observations (goes down) (bold)",
            ],
            vec![
                " (from above)",
                "1956 (bold)",
                "1957 (bold)",
                " (from above)"
            ],
            vec!["Kayes", "12", "14", "dont deux/à /Yélimané"],
            vec!["Ségou", "9", "[illegible]", ""],
        ]
    );
    // No mark of the table is left among the words, and every table ends on a line of its own.
    assert!(!xml.contains("&lt;t"), "{xml}");
    assert_eq!(xml.matches("</w:tbl><w:p").count(), 3);
    assert!(!xml.contains("bidiVisual"));
}

/// Its columns fill the page at most. A table too wide for its words is set closer, then smaller,
/// so that no number is cut over two lines.
#[test]
fn a_word_table_is_no_wider_than_the_page() {
    let set = |cells: &[&str]| {
        let cells: String = cells.iter().map(|c| format!("<td>{c}</td>")).collect();
        let mut doc = doc();
        doc.parts.truncate(1);
        doc.parts[0].text = format!("<table><tr>{cells}</tr></table>");
        let xml = docx_document_xml(&run(ExportFormat::Docx, &doc));
        let columns = xml.split("<w:gridCol w:w=\"").skip(1);
        let columns = columns.filter_map(|c| c.split('"').next()?.parse().ok());
        let columns: Vec<usize> = columns.collect();
        assert!(columns.iter().sum::<usize>() <= 8_504, "{columns:?}");
        let words = xml.split_once("<w:tbl>").map_or("", |(_, table)| table);
        let size = words
            .split_once("<w:sz w:val=\"")
            .map(|(_, size)| &size[..2]);
        (columns, size.map(String::from))
    };
    // Short words take what they need.
    assert_eq!(set(&["Kayes", "12"]), (vec![805, 460], None));
    // A long text takes what the others leave it, their words whole.
    let long = "Le Gouverneur a visité toutes les écoles du cercle. ".repeat(6);
    let (columns, size) = set(&["12", &long, "Yélimané"]);
    assert!(
        columns[0] >= 460 && columns[1] > 6_000 && columns[2] >= 1_150,
        "{columns:?}"
    );
    assert_eq!(size, None);
    // Fourteen columns keep the size of the text, twenty are set smaller.
    let (columns, size) = set(&["1958"; 14]);
    assert!(columns[0] >= 4 * 115 + 80 && size.is_none(), "{columns:?}");
    let (columns, size) = set(&["1958"; 20]);
    assert!(columns[0] >= 4 * 80 + 80, "{columns:?}");
    assert_eq!(size.as_deref(), Some("14"));
    // Past that, no smaller than six points.
    assert_eq!(set(&["1958"; 60]).1.as_deref(), Some("12"));
}

/// An Arabic table starts on the right, in Word as on its page.
#[test]
fn an_arabic_table_starts_on_the_right_in_word() {
    let mut doc = doc();
    doc.parts[1].text =
        "<table><tr><th>المدينة</th><th>1957</th></tr><tr><td>باماكو</td><td>12</td></tr></table>"
            .into();
    let xml = docx_document_xml(&run(ExportFormat::Docx, &doc));
    assert_eq!(xml.matches("<w:tblPr><w:bidiVisual /><w:tblW").count(), 1);
    assert_eq!(xml.matches("<w:tblPr><w:tblW").count(), 1);
    assert!(!xml.contains("KalamuRightToLeft"));
}
